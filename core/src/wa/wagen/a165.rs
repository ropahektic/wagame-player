//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x594150 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_594150(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x594150, 0);
        let mut pc = 0x594150u32;
        loop {
            match pc {
            0x594150 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi;
                edi = eax;
                if fl_a == fl_b { pc = 0x5941DA; continue; }
                pc = 0x594165;
                continue;
            }
            0x594165 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                ecx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                edx = ecx.wrapping_sub(0x11);
                fl_a = edx; fl_b = 8;
                if fl_a >= fl_b { pc = 0x5941AA; continue; }
                pc = 0x594172;
                continue;
            }
            0x594172 => {
                edx = (self.m.r8(esp.wrapping_add(0x14)) as u32);
                eax = (eax & 0xFF);
                let addo = 0x11;
                edx = edx.wrapping_add(0x11);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5941A5; continue; }
                pc = 0x594181;
                continue;
            }
            0x594181 => {
                edx = ebp;
                fl_a = edx; fl_b = esi;
                edx = edx.wrapping_sub(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edx.wrapping_add(ecx.wrapping_mul(8)).wrapping_sub(0x88);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59419B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593d60(&mut r) { self.gen_bt.push(0x59419B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x594150, 0x59419B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5941E8; continue; }
                pc = 0x59419F;
                continue;
            }
            0x59419F => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5941D2;
                continue;
            }
            0x5941A5 => {
                self.m.w8(esi, (0x3F) as u8);
                pc = 0x5941C7;
                continue;
            }
            0x5941AA => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x1F) & 0xFF);
                if fl_a != fl_b { pc = 0x5941C5; continue; }
                pc = 0x5941AE;
                continue;
            }
            0x5941AE => {
                fl_a = esi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5941B7; continue; }
                pc = 0x5941B2;
                continue;
            }
            0x5941B2 => {
                self.m.w8(esi, (0x3A) as u8);
                pc = 0x5941C7;
                continue;
            }
            0x5941B7 => {
                eax = (self.m.r8(esi.wrapping_sub(1)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5941C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5938f0(&mut r) { self.gen_bt.push(0x5941C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x594150, 0x5941C1);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5941D2; continue; }
                pc = 0x5941C5;
                continue;
            }
            0x5941C5 => {
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                pc = 0x5941C7;
                continue;
            }
            0x5941C7 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                pc = 0x5941D2;
                continue;
            }
            0x5941D2 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x594165; continue; }
                pc = 0x5941DA;
                continue;
            }
            0x5941DA => {
                self.m.w8(esi, (0) as u8);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5941E8 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                esi = ebp;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                ecx = esi.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B8F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x594201);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x594201); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x594150, 0x594201);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w8(edi.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(1), (0) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp.wrapping_sub(1);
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

    /// WA 0x594220 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_594220(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x594220, 0);
        let mut pc = 0x594220u32;
        loop {
            match pc {
            0x594220 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x7A0EE4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                fl_c = ((esi as u64) >> (32 - 14)) as u32 & 1;
                esi = esi.wrapping_shl(0xE & 31);
                fl_a = esi; fl_b = 0;
                ecx = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x77D648;
                esi = esi.wrapping_add(0x77D648);
                fl_a = esi; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x594240;
                continue;
            }
            0x594240 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x594240; continue; }
                pc = 0x594249;
                continue;
            }
            0x594249 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                fl_a = ecx; fl_b = 0x3FFF;
                if fl_a < fl_b { pc = 0x59427A; continue; }
                pc = 0x594253;
                continue;
            }
            0x594253 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B8F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x594263);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x594263); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x594220, 0x594263);
                ebx = self.m.r32(0x7A0EE4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w8(esi.wrapping_add(0x3FFF), (0) as u8);
                ecx = 0x3FFF;
                pc = 0x59428C;
                continue;
            }
            0x59427A => {
                edi = esi;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                pc = 0x594280;
                continue;
            }
            0x594280 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edi.wrapping_add(eax.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x594280; continue; }
                pc = 0x59428C;
                continue;
            }
            0x59428C => {
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebx.wrapping_mul(4).wrapping_add(0x77D628), (ecx));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = ebx & 7;
                fl_a = ebx; fl_b = 0;
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x7A0EE4, (ebx));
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

    /// WA 0x5942b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5942b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5942B0, 0);
        let mut pc = 0x5942B0u32;
        loop {
            match pc {
            0x5942B0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x77D648;
                eax = eax.wrapping_sub(0x77D648);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (14 - 1)) & 1;
                eax = (eax >> (0xE & 31));
                fl_a = eax; fl_b = 0;
                ebp = eax;
                ebx = self.m.r32(ebp.wrapping_mul(4).wrapping_add(0x77D628));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                fl_c = ((edi as u64) >> (32 - 14)) as u32 & 1;
                edi = edi.wrapping_shl(0xE & 31);
                fl_a = edi; fl_b = 0;
                esi = edi;
                eax = ecx;
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                edx = eax.wrapping_add(1);
                let addo = 0x781648;
                esi = esi.wrapping_add(0x781648);
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x5942E0;
                continue;
            }
            0x5942E0 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5942E0; continue; }
                pc = 0x5942E9;
                continue;
            }
            0x5942E9 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x10)));
                edx = esi.wrapping_sub(1);
                fl_a = eax; fl_b = edx;
                if fl_a < fl_b { pc = 0x59431B; continue; }
                pc = 0x5942F4;
                continue;
            }
            0x5942F4 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66B8F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x594300);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x594300); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5942B0, 0x594300);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = edi.wrapping_add(0x781647);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1), (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_mul(4).wrapping_add(0x77D628), (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x59431B => {
                esi = ebx;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                pc = 0x594320;
                continue;
            }
            0x594320 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x594320; continue; }
                pc = 0x59432C;
                continue;
            }
            0x59432C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_mul(4).wrapping_add(0x77D628), (eax));
                ebp = self.m.r32(esp);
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

    /// WA 0x594340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_594340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x594340, 0);
        let mut pc = 0x594340u32;
        loop {
            match pc {
            0x594340 => {
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(4));
                if fl_a == 0 { pc = 0x594360; continue; }
                pc = 0x59434D;
                continue;
            }
            0x59434D => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x594360; continue; }
                pc = 0x594359;
                continue;
            }
            0x594359 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                pc = 0x594383;
                continue;
            }
            0x594360 => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x59437C; continue; }
                pc = 0x594369;
                continue;
            }
            0x594369 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x59437C; continue; }
                pc = 0x594375;
                continue;
            }
            0x594375 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                pc = 0x594383;
                continue;
            }
            0x59437C => {
                eax = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x697708));
                pc = 0x594383;
                continue;
            }
            0x594383 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x594389);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594220(&mut r) { self.gen_bt.push(0x594389); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x594340, 0x594389);
                esi = eax;
                eax = self.m.r32(0x7A0ED8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5943A4; continue; }
                pc = 0x594394;
                continue;
            }
            0x594394 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59439A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x59439A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x594340, 0x59439A);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59439F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x59439F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x594340, 0x59439F);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x5943A4;
                continue;
            }
            0x5943A4 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = esi;
                if fl_a == fl_b { pc = 0x5943C4; continue; }
                pc = 0x5943AB;
                continue;
            }
            0x5943AB => {
                pc = 0x5943B0;
                continue;
            }
            0x5943B0 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5943B0; continue; }
                pc = 0x5943C4;
                continue;
            }
            0x5943C4 => {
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

    /// WA 0x5967b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5967b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5967B0, 0);
        let mut pc = 0x5967B0u32;
        loop {
            match pc {
            0x5967B0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A9D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x4C;
                esp = esp.wrapping_sub(0x4C);
                { let v = 0x12; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6441FC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0xC);
                self.m.w32(esp.wrapping_add(0x24), (0xF));
                self.m.w32(esp.wrapping_add(0x20), (0));
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5967F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4035a0(&mut r) { self.gen_bt.push(0x5967F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5967B0, 0x5967F3);
                eax = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                self.m.w32(esp.wrapping_add(0x58), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x596809);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_402180(&mut r) { self.gen_bt.push(0x596809); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5967B0, 0x596809);
                { let v = 0x681D70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (0x622BDC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x596820);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x596820); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5967B0, 0x596820);
                return Err(Gap::Insn(0x596820));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5978a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5978a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5978A0, 0);
        let mut pc = 0x5978A0u32;
        loop {
            match pc {
            0x5978A0 => {
                eax = self.m.r32(0x7A0EE4);
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 14)) as u32 & 1;
                eax = eax.wrapping_shl(0xE & 31);
                fl_a = eax; fl_b = 0;
                esi = eax.wrapping_add(0x77D648);
                eax = eax.wrapping_add(0x781648);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5978CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594150(&mut r) { self.gen_bt.push(0x5978CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5978A0, 0x5978CA);
                ecx = self.m.r32(0x7A0EE4);
                self.m.w32(ecx.wrapping_mul(4).wrapping_add(0x77D628), (eax));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                eax = esi;
                self.m.w32(0x7A0EE4, (ecx));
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

    /// WA 0x5978f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5978f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5978F0, 0);
        let mut pc = 0x5978F0u32;
        loop {
            match pc {
            0x5978F0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(0x7A0EE4);
                eax = self.m.r32(0x7A0EE0);
                fl_c = ((ecx as u64) >> (32 - 14)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xE & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x77D648);
                if fl_a == 0 { pc = 0x59791D; continue; }
                pc = 0x59790A;
                continue;
            }
            0x59790A => {
                edx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4))); fl_b = 0;
                edx = edx.wrapping_add(esi.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x59791D; continue; }
                pc = 0x597916;
                continue;
            }
            0x597916 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(edx);
                eax = eax.wrapping_add(self.m.r32(edx));
                fl_a = eax; fl_b = addo;
                pc = 0x597939;
                continue;
            }
            0x59791D => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x597932; continue; }
                pc = 0x597926;
                continue;
            }
            0x597926 => {
                edx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4))); fl_b = 0;
                edx = edx.wrapping_add(esi.wrapping_mul(4));
                if fl_a != fl_b { pc = 0x597916; continue; }
                pc = 0x597932;
                continue;
            }
            0x597932 => {
                eax = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x697708));
                pc = 0x597939;
                continue;
            }
            0x597939 => {
                ecx = ecx.wrapping_add(0x781648);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x597950);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594150(&mut r) { self.gen_bt.push(0x597950); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5978F0, 0x597950);
                ecx = self.m.r32(0x7A0EE4);
                self.m.w32(ecx.wrapping_mul(4).wrapping_add(0x77D628), (eax));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                ecx = ecx & 7;
                fl_a = ecx; fl_b = 0;
                eax = edi;
                self.m.w32(0x7A0EE4, (ecx));
                edi = self.m.r32(esp);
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

    /// WA 0x597970 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_597970(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x597970, 0);
        let mut pc = 0x597970u32;
        loop {
            match pc {
            0x597970 => {
                fl_a = eax; fl_b = 0x77D648;
                eax = eax.wrapping_sub(0x77D648);
                fl_c = (eax >> (14 - 1)) & 1;
                eax = (eax >> (0xE & 31));
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x77D628));
                fl_c = ((eax as u64) >> (32 - 14)) as u32 & 1;
                eax = eax.wrapping_shl(0xE & 31);
                fl_a = eax; fl_b = 0;
                let addo = 0x781648;
                eax = eax.wrapping_add(0x781648);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x59799F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594150(&mut r) { self.gen_bt.push(0x59799F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x597970, 0x59799F);
                self.m.w32(esi.wrapping_mul(4).wrapping_add(0x77D628), (eax));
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

    /// WA 0x5979b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5979b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5979B0, 0);
        let mut pc = 0x5979B0u32;
        loop {
            match pc {
            0x5979B0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x77D648;
                eax = eax.wrapping_sub(0x77D648);
                fl_c = (eax >> (14 - 1)) & 1;
                eax = (eax >> (0xE & 31));
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5979D8; continue; }
                pc = 0x5979C5;
                continue;
            }
            0x5979C5 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x5979D8; continue; }
                pc = 0x5979D1;
                continue;
            }
            0x5979D1 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                pc = 0x5979F4;
                continue;
            }
            0x5979D8 => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5979ED; continue; }
                pc = 0x5979E1;
                continue;
            }
            0x5979E1 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                if fl_a != fl_b { pc = 0x5979D1; continue; }
                pc = 0x5979ED;
                continue;
            }
            0x5979ED => {
                eax = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x697708));
                pc = 0x5979F4;
                continue;
            }
            0x5979F4 => {
                ecx = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x77D628));
                edx = esi;
                fl_c = ((edx as u64) >> (32 - 14)) as u32 & 1;
                edx = edx.wrapping_shl(0xE & 31);
                fl_a = edx; fl_b = 0;
                let addo = 0x781648;
                edx = edx.wrapping_add(0x781648);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x597A17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_594150(&mut r) { self.gen_bt.push(0x597A17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5979B0, 0x597A17);
                self.m.w32(esi.wrapping_mul(4).wrapping_add(0x77D628), (eax));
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

    /// WA 0x597b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_597b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x597B50, 0);
        let mut pc = 0x597B50u32;
        loop {
            match pc {
            0x597B50 => {
                edx = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax.wrapping_add(ecx.wrapping_mul(1));
                if fl_a == 0 { pc = 0x597B72; continue; }
                pc = 0x597B66;
                continue;
            }
            0x597B66 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x597B6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x597B6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x597B50, 0x597B6F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x597B72;
                continue;
            }
            0x597B72 => {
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

}
