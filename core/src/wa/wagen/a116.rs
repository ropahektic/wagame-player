//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x458440 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_458440(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x458440, 0);
        let mut pc = 0x458440u32;
        loop {
            match pc {
            0x458440 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = edx; fl_b = 0x10;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(4);
                if fl_a < fl_b { pc = 0x45845D; continue; }
                pc = 0x458459;
                continue;
            }
            0x458459 => {
                eax = self.m.r32(ebx);
                pc = 0x45845F;
                continue;
            }
            0x45845D => {
                eax = ebx;
                pc = 0x45845F;
                continue;
            }
            0x45845F => {
                fl_a = ecx; fl_b = eax;
                if fl_a < fl_b { pc = 0x45848F; continue; }
                pc = 0x458463;
                continue;
            }
            0x458463 => {
                fl_a = edx; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x45846C; continue; }
                pc = 0x458468;
                continue;
            }
            0x458468 => {
                eax = self.m.r32(ebx);
                pc = 0x45846E;
                continue;
            }
            0x45846C => {
                eax = ebx;
                pc = 0x45846E;
                continue;
            }
            0x45846E => {
                edi = self.m.r32(esi.wrapping_add(0x14));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                if fl_a <= fl_b { pc = 0x45848F; continue; }
                pc = 0x458477;
                continue;
            }
            0x458477 => {
                fl_a = edx; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x45847E; continue; }
                pc = 0x45847C;
                continue;
            }
            0x45847C => {
                ebx = self.m.r32(ebx);
                pc = 0x45847E;
                continue;
            }
            0x45847E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x458488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458930(&mut r) { self.gen_bt.push(0x458488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458440, 0x458488);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x45848F => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = ecx; fl_b = ebp;
                if fl_a <= fl_b { pc = 0x4584A2; continue; }
                pc = 0x45849B;
                continue;
            }
            0x45849B => {
                edx = eax.wrapping_add(ebp.wrapping_mul(1));
                fl_a = edx; fl_b = eax;
                if fl_a >= fl_b { pc = 0x4584A7; continue; }
                pc = 0x4584A2;
                continue;
            }
            0x4584A2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4584A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f016b(&mut r) { self.gen_bt.push(0x4584A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458440, 0x4584A7);
                pc = 0x4584A7;
                continue;
            }
            0x4584A7 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x45851F; continue; }
                pc = 0x4584AB;
                continue;
            }
            0x4584AB => {
                edi = self.m.r32(esi.wrapping_add(0x14));
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0xFFFFFFFE;
                if fl_a <= fl_b { pc = 0x4584BA; continue; }
                pc = 0x4584B5;
                continue;
            }
            0x4584B5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4584BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f016b(&mut r) { self.gen_bt.push(0x4584BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458440, 0x4584BA);
                pc = 0x4584BA;
                continue;
            }
            0x4584BA => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = edi;
                if fl_a >= fl_b { pc = 0x4584DD; continue; }
                pc = 0x4584C1;
                continue;
            }
            0x4584C1 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4584CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403440(&mut r) { self.gen_bt.push(0x4584CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458440, 0x4584CD);
                fl_a = edi & edi; fl_b = 0;
                pc = 0x4584CF;
                continue;
            }
            0x4584CF => {
                if fl_a == 0 { pc = 0x45851F; continue; }
                pc = 0x4584D1;
                continue;
            }
            0x4584D1 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x4584F7; continue; }
                pc = 0x4584D9;
                continue;
            }
            0x4584D9 => {
                edx = self.m.r32(ebx);
                pc = 0x4584F9;
                continue;
            }
            0x4584DD => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x4584CF; continue; }
                pc = 0x4584E1;
                continue;
            }
            0x4584E1 => {
                fl_a = eax; fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                if fl_a < fl_b { pc = 0x4584EB; continue; }
                pc = 0x4584E9;
                continue;
            }
            0x4584E9 => {
                ebx = self.m.r32(ebx);
                pc = 0x4584EB;
                continue;
            }
            0x4584EB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ebx, (0) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4584F7 => {
                edx = ebx;
                pc = 0x4584F9;
                continue;
            }
            0x4584F9 => {
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45850D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x45850D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458440, 0x45850D);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                if fl_a < fl_b { pc = 0x45851B; continue; }
                pc = 0x458519;
                continue;
            }
            0x458519 => {
                ebx = self.m.r32(ebx);
                pc = 0x45851B;
                continue;
            }
            0x45851B => {
                self.m.w8(ebx.wrapping_add(edi.wrapping_mul(1)), (0) as u8);
                pc = 0x45851F;
                continue;
            }
            0x45851F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x458930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_458930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x458930, 0);
        let mut pc = 0x458930u32;
        loop {
            match pc {
            0x458930 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = edi;
                if fl_a >= fl_b { pc = 0x458949; continue; }
                pc = 0x458944;
                continue;
            }
            0x458944 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x458949);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f01aa(&mut r) { self.gen_bt.push(0x458949); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458930, 0x458949);
                pc = 0x458949;
                continue;
            }
            0x458949 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_a = eax; fl_b = ebx;
                if fl_a >= fl_b { pc = 0x458954; continue; }
                pc = 0x458952;
                continue;
            }
            0x458952 => {
                ebx = eax;
                pc = 0x458954;
                continue;
            }
            0x458954 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = ecx; fl_b = ebx;
                if fl_a <= fl_b { pc = 0x458967; continue; }
                pc = 0x458960;
                continue;
            }
            0x458960 => {
                edx = eax.wrapping_add(ebx.wrapping_mul(1));
                fl_a = edx; fl_b = eax;
                if fl_a >= fl_b { pc = 0x45896C; continue; }
                pc = 0x458967;
                continue;
            }
            0x458967 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x45896C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f016b(&mut r) { self.gen_bt.push(0x45896C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458930, 0x45896C);
                pc = 0x45896C;
                continue;
            }
            0x45896C => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x458A18; continue; }
                pc = 0x458974;
                continue;
            }
            0x458974 => {
                edi = self.m.r32(esi.wrapping_add(0x14));
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0xFFFFFFFE;
                if fl_a <= fl_b { pc = 0x458983; continue; }
                pc = 0x45897E;
                continue;
            }
            0x45897E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x458983);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5f016b(&mut r) { self.gen_bt.push(0x458983); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458930, 0x458983);
                pc = 0x458983;
                continue;
            }
            0x458983 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = edi;
                if fl_a >= fl_b { pc = 0x4589A5; continue; }
                pc = 0x45898A;
                continue;
            }
            0x45898A => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x458996);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_403440(&mut r) { self.gen_bt.push(0x458996); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458930, 0x458996);
                fl_a = edi & edi; fl_b = 0;
                pc = 0x458998;
                continue;
            }
            0x458998 => {
                if fl_a == 0 { pc = 0x458A18; continue; }
                pc = 0x45899A;
                continue;
            }
            0x45899A => {
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = 0x10;
                if fl_a < fl_b { pc = 0x4589CD; continue; }
                pc = 0x4589A0;
                continue;
            }
            0x4589A0 => {
                ebp = self.m.r32(ebp.wrapping_add(4));
                pc = 0x4589D0;
                continue;
            }
            0x4589A5 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x458998; continue; }
                pc = 0x4589A9;
                continue;
            }
            0x4589A9 => {
                fl_a = eax; fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                if fl_a < fl_b { pc = 0x4589BF; continue; }
                pc = 0x4589B1;
                continue;
            }
            0x4589B1 => {
                eax = self.m.r32(esi.wrapping_add(4));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax, (0) as u8);
                eax = esi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4589BF => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(eax, (0) as u8);
                eax = esi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x4589CD => {
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                pc = 0x4589D0;
                continue;
            }
            0x4589D0 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = 0x10;
                if fl_a < fl_b { pc = 0x4589DD; continue; }
                pc = 0x4589D8;
                continue;
            }
            0x4589D8 => {
                edx = self.m.r32(esi.wrapping_add(4));
                pc = 0x4589E0;
                continue;
            }
            0x4589DD => {
                edx = esi.wrapping_add(4);
                pc = 0x4589E0;
                continue;
            }
            0x4589E0 => {
                ecx = self.m.r32(esi.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x4589F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1184(&mut r) { self.gen_bt.push(0x4589F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x458930, 0x4589F6);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x18)); fl_b = 0x10;
                self.m.w32(esi.wrapping_add(0x14), (edi));
                if fl_a < fl_b { pc = 0x458A11; continue; }
                pc = 0x458A02;
                continue;
            }
            0x458A02 => {
                eax = self.m.r32(esi.wrapping_add(4));
                self.m.w8(eax.wrapping_add(edi.wrapping_mul(1)), (0) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x458A11 => {
                eax = esi.wrapping_add(4);
                self.m.w8(eax.wrapping_add(edi.wrapping_mul(1)), (0) as u8);
                pc = 0x458A18;
                continue;
            }
            0x458A18 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

}
