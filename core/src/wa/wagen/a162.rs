//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x588ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_588ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x588AD0, 0);
        let mut pc = 0x588AD0u32;
        loop {
            match pc {
            0x588AD0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (ecx & 0xFFFF);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588CE4; continue; }
                pc = 0x588B14;
                continue;
            }
            0x588B14 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588CE4; continue; }
                pc = 0x588B51;
                continue;
            }
            0x588B51 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588CE4; continue; }
                pc = 0x588B8E;
                continue;
            }
            0x588B8E => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588CE4; continue; }
                pc = 0x588BCB;
                continue;
            }
            0x588BCB => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588CE4; continue; }
                pc = 0x588C08;
                continue;
            }
            0x588C08 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588CE4; continue; }
                pc = 0x588C45;
                continue;
            }
            0x588C45 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588CE4; continue; }
                pc = 0x588C7E;
                continue;
            }
            0x588C7E => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & !0xFF) | (((edx & 0xFF) ^ (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x588CE4; continue; }
                pc = 0x588CCF;
                continue;
            }
            0x588CCF => {
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x7FE0) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                fl_a = (((ecx & 0xFFFF) & 0xFFF0) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x588CED; continue; }
                pc = 0x588CE4;
                continue;
            }
            0x588CE4 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x588CED => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x588d00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_588d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x588D00, 0);
        let mut pc = 0x588D00u32;
        loop {
            match pc {
            0x588D00 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                self.m.w32(esp.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588FE6; continue; }
                pc = 0x588D5F;
                continue;
            }
            0x588D5F => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588FE6; continue; }
                pc = 0x588DB9;
                continue;
            }
            0x588DB9 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588FE6; continue; }
                pc = 0x588E13;
                continue;
            }
            0x588E13 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588FE6; continue; }
                pc = 0x588E6D;
                continue;
            }
            0x588E6D => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588FE6; continue; }
                pc = 0x588EC7;
                continue;
            }
            0x588EC7 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588FE6; continue; }
                pc = 0x588F21;
                continue;
            }
            0x588F21 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588FE6; continue; }
                pc = 0x588F77;
                continue;
            }
            0x588F77 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & !0xFF) | (((edx & 0xFF) ^ (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x588FE6; continue; }
                pc = 0x588FC6;
                continue;
            }
            0x588FC6 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0xFFDF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x588FF0; continue; }
                pc = 0x588FE6;
                continue;
            }
            0x588FE6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x588FF0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x589000 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_589000(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x589000, 0);
        let mut pc = 0x589000u32;
        loop {
            match pc {
            0x589000 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = ecx & 0x1F;
                fl_a = ecx; fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                self.m.w32(esp.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589302; continue; }
                pc = 0x58905F;
                continue;
            }
            0x58905F => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589302; continue; }
                pc = 0x5890B9;
                continue;
            }
            0x5890B9 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589302; continue; }
                pc = 0x589113;
                continue;
            }
            0x589113 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589302; continue; }
                pc = 0x58916D;
                continue;
            }
            0x58916D => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589302; continue; }
                pc = 0x5891C7;
                continue;
            }
            0x5891C7 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589302; continue; }
                pc = 0x589221;
                continue;
            }
            0x589221 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589302; continue; }
                pc = 0x58927B;
                continue;
            }
            0x58927B => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & !0xFF) | (((edx & 0xFF) ^ (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589302; continue; }
                pc = 0x5892CA;
                continue;
            }
            0x5892CA => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = ecx & 1;
                fl_a = ecx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58930C; continue; }
                pc = 0x589302;
                continue;
            }
            0x589302 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58930C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x589320 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_589320(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x589320, 0);
        let mut pc = 0x589320u32;
        loop {
            match pc {
            0x589320 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                self.m.w32(esp.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589622; continue; }
                pc = 0x58937F;
                continue;
            }
            0x58937F => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589622; continue; }
                pc = 0x5893D9;
                continue;
            }
            0x5893D9 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589622; continue; }
                pc = 0x589433;
                continue;
            }
            0x589433 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589622; continue; }
                pc = 0x58948D;
                continue;
            }
            0x58948D => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589622; continue; }
                pc = 0x5894E7;
                continue;
            }
            0x5894E7 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589622; continue; }
                pc = 0x589541;
                continue;
            }
            0x589541 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF8) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589622; continue; }
                pc = 0x58959B;
                continue;
            }
            0x58959B => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & !0xFF) | (((edx & 0xFF) ^ (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589622; continue; }
                pc = 0x5895EA;
                continue;
            }
            0x5895EA => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58962C; continue; }
                pc = 0x589622;
                continue;
            }
            0x589622 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58962C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x589640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_589640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x589640, 0);
        let mut pc = 0x589640u32;
        loop {
            match pc {
            0x589640 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = ecx & 0x7F;
                fl_a = ecx; fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                self.m.w32(esp.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589942; continue; }
                pc = 0x58969F;
                continue;
            }
            0x58969F => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589942; continue; }
                pc = 0x5896F9;
                continue;
            }
            0x5896F9 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589942; continue; }
                pc = 0x589753;
                continue;
            }
            0x589753 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589942; continue; }
                pc = 0x5897AD;
                continue;
            }
            0x5897AD => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589942; continue; }
                pc = 0x589807;
                continue;
            }
            0x589807 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589942; continue; }
                pc = 0x589861;
                continue;
            }
            0x589861 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFF0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589942; continue; }
                pc = 0x5898BB;
                continue;
            }
            0x5898BB => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & !0xFF) | (((edx & 0xFF) ^ (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589942; continue; }
                pc = 0x58990A;
                continue;
            }
            0x58990A => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0xF;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58994C; continue; }
                pc = 0x589942;
                continue;
            }
            0x589942 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58994C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x589960 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_589960(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x589960, 0);
        let mut pc = 0x589960u32;
        loop {
            match pc {
            0x589960 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = (self.m.r16(eax) as u32);
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                self.m.w32(esp.wrapping_add(4), (ecx));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589C12; continue; }
                pc = 0x5899B4;
                continue;
            }
            0x5899B4 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589C12; continue; }
                pc = 0x589A03;
                continue;
            }
            0x589A03 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589C12; continue; }
                pc = 0x589A52;
                continue;
            }
            0x589A52 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589C12; continue; }
                pc = 0x589AA1;
                continue;
            }
            0x589AA1 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589C12; continue; }
                pc = 0x589AF0;
                continue;
            }
            0x589AF0 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589C12; continue; }
                pc = 0x589B3F;
                continue;
            }
            0x589B3F => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFE0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589C12; continue; }
                pc = 0x589B8E;
                continue;
            }
            0x589B8E => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & !0xFF) | (((edx & 0xFF) ^ (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589C12; continue; }
                pc = 0x589BDA;
                continue;
            }
            0x589BDA => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x1F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = ecx & 0xF;
                fl_a = ecx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x589C1C; continue; }
                pc = 0x589C12;
                continue;
            }
            0x589C12 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x589C1C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x589c30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_589c30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x589C30, 0);
        let mut pc = 0x589C30u32;
        loop {
            match pc {
            0x589C30 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = (self.m.r16(eax) as u32);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589F5B; continue; }
                pc = 0x589C95;
                continue;
            }
            0x589C95 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589F5B; continue; }
                pc = 0x589CF4;
                continue;
            }
            0x589CF4 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589F5B; continue; }
                pc = 0x589D53;
                continue;
            }
            0x589D53 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589F5B; continue; }
                pc = 0x589DB2;
                continue;
            }
            0x589DB2 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589F5B; continue; }
                pc = 0x589E11;
                continue;
            }
            0x589E11 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589F5B; continue; }
                pc = 0x589E70;
                continue;
            }
            0x589E70 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFFC0) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589F5B; continue; }
                pc = 0x589ECF;
                continue;
            }
            0x589ECF => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & !0xFF) | (((edx & 0xFF) ^ (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x589F5B; continue; }
                pc = 0x589F23;
                continue;
            }
            0x589F23 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = ecx & 0x1F;
                fl_a = ecx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x589F65; continue; }
                pc = 0x589F5B;
                continue;
            }
            0x589F5B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x589F65 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x589f70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_589f70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x589F70, 0);
        let mut pc = 0x589F70u32;
        loop {
            match pc {
            0x589F70 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = (self.m.r16(eax) as u32);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A293; continue; }
                pc = 0x589FD5;
                continue;
            }
            0x589FD5 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A293; continue; }
                pc = 0x58A034;
                continue;
            }
            0x58A034 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A293; continue; }
                pc = 0x58A093;
                continue;
            }
            0x58A093 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A293; continue; }
                pc = 0x58A0F2;
                continue;
            }
            0x58A0F2 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A293; continue; }
                pc = 0x58A151;
                continue;
            }
            0x58A151 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A293; continue; }
                pc = 0x58A1B0;
                continue;
            }
            0x58A1B0 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF80) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A293; continue; }
                pc = 0x58A20F;
                continue;
            }
            0x58A20F => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r8(eax.wrapping_add(2)) as u32);
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A293; continue; }
                pc = 0x58A25B;
                continue;
            }
            0x58A25B => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58A29D; continue; }
                pc = 0x58A293;
                continue;
            }
            0x58A293 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58A29D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58a2b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58a2b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58A2B0, 0);
        let mut pc = 0x58A2B0u32;
        loop {
            match pc {
            0x58A2B0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = (self.m.r16(eax) as u32);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A5D5; continue; }
                pc = 0x58A315;
                continue;
            }
            0x58A315 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A5D5; continue; }
                pc = 0x58A374;
                continue;
            }
            0x58A374 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A5D5; continue; }
                pc = 0x58A3D3;
                continue;
            }
            0x58A3D3 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A5D5; continue; }
                pc = 0x58A432;
                continue;
            }
            0x58A432 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A5D5; continue; }
                pc = 0x58A491;
                continue;
            }
            0x58A491 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A5D5; continue; }
                pc = 0x58A4F0;
                continue;
            }
            0x58A4F0 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFF00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A5D5; continue; }
                pc = 0x58A54F;
                continue;
            }
            0x58A54F => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A5D5; continue; }
                pc = 0x58A5A0;
                continue;
            }
            0x58A5A0 => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = ecx & 0x7F;
                fl_a = ecx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58A5DF; continue; }
                pc = 0x58A5D5;
                continue;
            }
            0x58A5D5 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58A5DF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58a5f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58a5f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58A5F0, 0);
        let mut pc = 0x58A5F0u32;
        loop {
            match pc {
            0x58A5F0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = (self.m.r16(eax) as u32);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A917; continue; }
                pc = 0x58A655;
                continue;
            }
            0x58A655 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A917; continue; }
                pc = 0x58A6B4;
                continue;
            }
            0x58A6B4 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A917; continue; }
                pc = 0x58A713;
                continue;
            }
            0x58A713 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A917; continue; }
                pc = 0x58A772;
                continue;
            }
            0x58A772 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A917; continue; }
                pc = 0x58A7D1;
                continue;
            }
            0x58A7D1 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A917; continue; }
                pc = 0x58A830;
                continue;
            }
            0x58A830 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFE00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A917; continue; }
                pc = 0x58A88F;
                continue;
            }
            0x58A88F => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58A917; continue; }
                pc = 0x58A8E0;
                continue;
            }
            0x58A8E0 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (self.m.r8(eax.wrapping_add(2)) as u32);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58A921; continue; }
                pc = 0x58A917;
                continue;
            }
            0x58A917 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58A921 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58a930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58a930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58A930, 0);
        let mut pc = 0x58A930u32;
        loop {
            match pc {
            0x58A930 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = (self.m.r16(eax) as u32);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AC5C; continue; }
                pc = 0x58A995;
                continue;
            }
            0x58A995 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AC5C; continue; }
                pc = 0x58A9F4;
                continue;
            }
            0x58A9F4 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AC5C; continue; }
                pc = 0x58AA53;
                continue;
            }
            0x58AA53 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AC5C; continue; }
                pc = 0x58AAB2;
                continue;
            }
            0x58AAB2 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AC5C; continue; }
                pc = 0x58AB11;
                continue;
            }
            0x58AB11 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AC5C; continue; }
                pc = 0x58AB70;
                continue;
            }
            0x58AB70 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xFC00) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AC5C; continue; }
                pc = 0x58ABCF;
                continue;
            }
            0x58ABCF => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AC5C; continue; }
                pc = 0x58AC20;
                continue;
            }
            0x58AC20 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x1FF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58AC66; continue; }
                pc = 0x58AC5C;
                continue;
            }
            0x58AC5C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58AC66 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58ac70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58ac70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58AC70, 0);
        let mut pc = 0x58AC70u32;
        loop {
            match pc {
            0x58AC70 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = (self.m.r16(eax) as u32);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AF7F; continue; }
                pc = 0x58ACD5;
                continue;
            }
            0x58ACD5 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AF7F; continue; }
                pc = 0x58AD34;
                continue;
            }
            0x58AD34 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AF7F; continue; }
                pc = 0x58AD93;
                continue;
            }
            0x58AD93 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AF7F; continue; }
                pc = 0x58ADF2;
                continue;
            }
            0x58ADF2 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AF7F; continue; }
                pc = 0x58AE51;
                continue;
            }
            0x58AE51 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AF7F; continue; }
                pc = 0x58AEB0;
                continue;
            }
            0x58AEB0 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF800) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AF7F; continue; }
                pc = 0x58AF0B;
                continue;
            }
            0x58AF0B => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58AF7F; continue; }
                pc = 0x58AF5C;
                continue;
            }
            0x58AF5C => {
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x3FF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x7FF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58AF89; continue; }
                pc = 0x58AF7F;
                continue;
            }
            0x58AF7F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58AF89 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58af90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58af90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58AF90, 0);
        let mut pc = 0x58AF90u32;
        loop {
            match pc {
            0x58AF90 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = (self.m.r16(eax) as u32);
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & 0xFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B293; continue; }
                pc = 0x58AFF5;
                continue;
            }
            0x58AFF5 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B293; continue; }
                pc = 0x58B054;
                continue;
            }
            0x58B054 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B293; continue; }
                pc = 0x58B0B3;
                continue;
            }
            0x58B0B3 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B293; continue; }
                pc = 0x58B112;
                continue;
            }
            0x58B112 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B293; continue; }
                pc = 0x58B171;
                continue;
            }
            0x58B171 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B293; continue; }
                pc = 0x58B1D0;
                continue;
            }
            0x58B1D0 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (self.m.r16(eax) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(esp.wrapping_add(0xC)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0xF000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B293; continue; }
                pc = 0x58B22B;
                continue;
            }
            0x58B22B => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edi = (edi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edi = (edi & !0xFFFF) | (((edi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((edi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edi & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B293; continue; }
                pc = 0x58B27C;
                continue;
            }
            0x58B27C => {
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x7FE) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                fl_a = (((ecx & 0xFFFF) & 0xFFF) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58B29D; continue; }
                pc = 0x58B293;
                continue;
            }
            0x58B293 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58B29D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58b2b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58b2b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58B2B0, 0);
        let mut pc = 0x58B2B0u32;
        loop {
            match pc {
            0x58B2B0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (ecx & 0xFFFF);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B4BF; continue; }
                pc = 0x58B2F5;
                continue;
            }
            0x58B2F5 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B4BF; continue; }
                pc = 0x58B334;
                continue;
            }
            0x58B334 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B4BF; continue; }
                pc = 0x58B373;
                continue;
            }
            0x58B373 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B4BF; continue; }
                pc = 0x58B3B2;
                continue;
            }
            0x58B3B2 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B4BF; continue; }
                pc = 0x58B3F1;
                continue;
            }
            0x58B3F1 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B4BF; continue; }
                pc = 0x58B430;
                continue;
            }
            0x58B430 => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xE000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B4BF; continue; }
                pc = 0x58B46B;
                continue;
            }
            0x58B46B => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) ^ (self.m.r16(eax) as u32)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(2)) as u32);
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x3FFF) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x1FFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B4BF; continue; }
                pc = 0x58B4B6;
                continue;
            }
            0x58B4B6 => {
                fl_a = (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32) & 0xFFC) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58B4C8; continue; }
                pc = 0x58B4BF;
                continue;
            }
            0x58B4BF => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58B4C8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58b4d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58b4d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58B4D0, 0);
        let mut pc = 0x58B4D0u32;
        loop {
            match pc {
            0x58B4D0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = (self.m.r8(eax.wrapping_add(4)) as u32);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = ecx & 1;
                fl_a = ecx; fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (ecx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B51B;
                continue;
            }
            0x58B51B => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B561;
                continue;
            }
            0x58B561 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B5A7;
                continue;
            }
            0x58B5A7 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B5ED;
                continue;
            }
            0x58B5ED => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B633;
                continue;
            }
            0x58B633 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B679;
                continue;
            }
            0x58B679 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B6BF;
                continue;
            }
            0x58B6BF => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B705;
                continue;
            }
            0x58B705 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B74B;
                continue;
            }
            0x58B74B => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B78D;
                continue;
            }
            0x58B78D => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xC000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58B803; continue; }
                pc = 0x58B7CF;
                continue;
            }
            0x58B7CF => {
                edx = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x1FF8) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x7FFE) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x3FFC) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58B80C; continue; }
                pc = 0x58B803;
                continue;
            }
            0x58B803 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58B80C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58b820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58b820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58B820, 0);
        let mut pc = 0x58B820u32;
        loop {
            match pc {
            0x58B820 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = (self.m.r8(eax.wrapping_add(4)) as u32);
                edx = (edx & !0xFFFF) | (((self.m.r16(eax) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = ecx & 3;
                fl_a = ecx; fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (ecx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58B86B;
                continue;
            }
            0x58B86B => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58B8B1;
                continue;
            }
            0x58B8B1 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58B8F7;
                continue;
            }
            0x58B8F7 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58B93D;
                continue;
            }
            0x58B93D => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58B983;
                continue;
            }
            0x58B983 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58B9C9;
                continue;
            }
            0x58B9C9 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58BA0F;
                continue;
            }
            0x58BA0F => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58BA55;
                continue;
            }
            0x58BA55 => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58BA9B;
                continue;
            }
            0x58BA9B => {
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58BADD;
                continue;
            }
            0x58BADD => {
                edx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4)) as u32);
                esi = (self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0x8000) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = (edx & 0xFFFF);
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (self.m.r8(eax.wrapping_add(4)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(esp.wrapping_add(8)) as u32)) & 0xFFFF);
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) & 0xFFFE) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x58BB57; continue; }
                pc = 0x58BB23;
                continue;
            }
            0x58BB23 => {
                edx = (self.m.r8(eax.wrapping_add(4)) as u32);
                esi = (esi & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFFFF) | (((self.m.r16(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(2)) as u32)) & 0xFFFF);
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x3FF0) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (self.m.r16(eax.wrapping_add(2)) as u32)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                esi = (esi & !0xFFFF) | (((esi & 0xFFFF) & 0xFFFC) & 0xFFFF);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (edx));
                edx = (edx & !0xFFFF) | (((edx & 0xFFFF) | (esi & 0xFFFF)) & 0xFFFF);
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) & 0x7FF8) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                ecx = (ecx & !0xFFFF) | (((ecx & 0xFFFF) | (edx & 0xFFFF)) & 0xFFFF);
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58BB60; continue; }
                pc = 0x58BB57;
                continue;
            }
            0x58BB57 => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x58BB60 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x58bb70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58bb70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58BB70, 0);
        let mut pc = 0x58BB70u32;
        loop {
            match pc {
            0x58BB70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x198));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi, (0x66B280));
                if fl_a == 0 { pc = 0x58BB8C; continue; }
                pc = 0x58BB83;
                continue;
            }
            0x58BB83 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x58BB89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x58BB89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x58BB70, 0x58BB89);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x58BB8C;
                continue;
            }
            0x58BB8C => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x58BB93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566330(&mut r) { self.gen_bt.push(0x58BB93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x58BB70, 0x58BB93);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x58BBA3; continue; }
                pc = 0x58BB9A;
                continue;
            }
            0x58BB9A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x58BBA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x58BBA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x58BB70, 0x58BBA0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x58BBA3;
                continue;
            }
            0x58BBA3 => {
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

    /// WA 0x58bbb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58bbb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58BBB0, 0);
        let mut pc = 0x58BBB0u32;
        loop {
            match pc {
            0x58BBB0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(ecx.wrapping_add(0x198));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x58BBC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x58BBC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x58BBB0, 0x58BBC3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x58bbd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_58bbd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x58BBD0, 0);
        let mut pc = 0x58BBD0u32;
        loop {
            match pc {
            0x58BBD0 => {
                eax = self.m.r32(ecx.wrapping_add(0x198));
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x58BBE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x58BBE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x58BBD0, 0x58BBE9);
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = !eax;
                eax = eax & esi;
                fl_a = eax; fl_b = 0;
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

}
