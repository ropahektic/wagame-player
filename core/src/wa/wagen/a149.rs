//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x524070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_524070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x524070, 0);
        let mut pc = 0x524070u32;
        loop {
            match pc {
            0x524070 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A248; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp, (0x664698));
                self.m.w32(ebp.wrapping_add(4), (0x68));
                self.m.w32(ebp.wrapping_add(8), (0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5240A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5240A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x5240A8);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5240B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5240B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x5240B4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a == 0 { pc = 0x5240E0; continue; }
                pc = 0x5240C7;
                continue;
            }
            0x5240C7 => {
                eax = self.m.r32(ebp.wrapping_add(4));
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5240D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5240D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x5240D8);
                self.m.w32(esi, (0x664144));
                pc = 0x5240E2;
                continue;
            }
            0x5240E0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5240E2;
                continue;
            }
            0x5240E2 => {
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x10), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5240F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5240F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x5240F4);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524100);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x524100); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x524100);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (1));
                if fl_a == 0 { pc = 0x52412C; continue; }
                pc = 0x524113;
                continue;
            }
            0x524113 => {
                eax = self.m.r32(ebp.wrapping_add(4));
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524124);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x524124); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x524124);
                self.m.w32(esi, (0x664144));
                pc = 0x52412E;
                continue;
            }
            0x52412C => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52412E;
                continue;
            }
            0x52412E => {
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x14), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524140);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x524140); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x524140);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52414C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52414C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x52414C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (2));
                if fl_a == 0 { pc = 0x524178; continue; }
                pc = 0x52415F;
                continue;
            }
            0x52415F => {
                eax = self.m.r32(ebp.wrapping_add(4));
                edi = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524170);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x524170); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524070, 0x524170);
                self.m.w32(esi, (0x664144));
                pc = 0x52417A;
                continue;
            }
            0x524178 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52417A;
                continue;
            }
            0x52417A => {
                self.m.w32(ebp.wrapping_add(0x18), (esi));
                self.m.w8(ebp.wrapping_add(0x1C), (0) as u8);
                ecx = 1;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x524190;
                continue;
            }
            0x524190 => {
                eax = 0x38E38E39;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (1 - 1)) & 1;
                edx = (edx >> (1 & 31));
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(edx.wrapping_mul(8));
                edi = ecx;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                fl_a = edi; fl_b = 6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5241A8; continue; }
                pc = 0x5241A5;
                continue;
            }
            0x5241A5 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                pc = 0x5241A8;
                continue;
            }
            0x5241A8 => {
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5241AE; continue; }
                pc = 0x5241AC;
                continue;
            }
            0x5241AC => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5241AE;
                continue;
            }
            0x5241AE => {
                self.m.w8(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x1C), ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x8F8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524190; continue; }
                pc = 0x5241BD;
                continue;
            }
            0x5241BD => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_add(0x914), (esi));
                self.m.w32(ebp.wrapping_add(0x918), (esi));
                self.m.w32(ebp.wrapping_add(0x91C), (esi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(0xC), (0x12345678));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5241f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5241f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5241F0, 0);
        let mut pc = 0x5241F0u32;
        loop {
            match pc {
            0x5241F0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esi, (0x664698));
                if fl_a == 0 { pc = 0x524209; continue; }
                pc = 0x524200;
                continue;
            }
            0x524200 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524209);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x524209); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5241F0, 0x524209);
                pc = 0x524209;
                continue;
            }
            0x524209 => {
                ecx = self.m.r32(esi.wrapping_add(0x14));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x524219; continue; }
                pc = 0x524210;
                continue;
            }
            0x524210 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524219);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x524219); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5241F0, 0x524219);
                pc = 0x524219;
                continue;
            }
            0x524219 => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x524229; continue; }
                pc = 0x524220;
                continue;
            }
            0x524220 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524229);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x524229); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5241F0, 0x524229);
                pc = 0x524229;
                continue;
            }
            0x524229 => {
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x524239; continue; }
                pc = 0x524230;
                continue;
            }
            0x524230 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524236);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x524236); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5241F0, 0x524236);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x524239;
                continue;
            }
            0x524239 => {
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

    /// WA 0x524240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_524240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x524240, 0);
        let mut pc = 0x524240u32;
        loop {
            match pc {
            0x524240 => {
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x918)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x918), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x918)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x918));
                fl_a = eax; fl_b = 0x64;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5242C0; continue; }
                pc = 0x52425E;
                continue;
            }
            0x52425E => {
                edi = 0xFFFFFF9C;
                pc = 0x524263;
                continue;
            }
            0x524263 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                eax = eax.wrapping_mul(0x19660D);
                ebp = self.m.r32(esi.wrapping_add(8));
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                ecx = ecx.wrapping_mul(0x19660D);
                edx = ecx.wrapping_add(0x3C6EF35F);
                self.m.w32(esi.wrapping_add(0xC), (edx));
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebp; fl_b = 2;
                ebp = ebp.wrapping_sub(2);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(4));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = ebp; fl_b = 2;
                ebp = ebp.wrapping_sub(2);
                { let n = ((edx as u64) << 32) | eax as u64; let d = ebp as u64; if d == 0 { return Err(Gap::Insn(0x5242A1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x10));
                ebx = self.m.r32(ecx);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5242B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5242B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524240, 0x5242B1);
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x918)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x918), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x918)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x918)); fl_b = 0x64;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524263; continue; }
                pc = 0x5242C0;
                continue;
            }
            0x5242C0 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                ebp = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(8));
                ebx = self.m.r32(eax.wrapping_add(0x10));
                eax = 2;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = eax;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                ecx = ebp.wrapping_add(ebx.wrapping_mul(2)).wrapping_add(1);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5243AD; continue; }
                pc = 0x5242F1;
                continue;
            }
            0x5242F1 => {
                edx = self.m.r32(esi.wrapping_add(4));
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 1;
                self.m.w32(esp.wrapping_add(0xC), (1));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x524396; continue; }
                pc = 0x524308;
                continue;
            }
            0x524308 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                eax = ecx;
                edx = 0xFFFFFFFE;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                edi = ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(1);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x524334;
                continue;
            }
            0x524330 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x524334;
                continue;
            }
            0x524334 => {
                edx = (self.m.r8(edx.wrapping_add(edi.wrapping_mul(1))) as u32);
                ebx = (self.m.r8(eax.wrapping_sub(1)) as u32);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                ebx = (self.m.r8(edi.wrapping_sub(2)) as u32);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                ebx = (self.m.r8(edi.wrapping_sub(1)) as u32);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                ebx = (self.m.r8(edi) as u32);
                ebp = (self.m.r8(eax) as u32);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                ebx = (self.m.r8(ecx.wrapping_add(1)) as u32);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                ebx = (self.m.r8(eax.wrapping_add(1)) as u32);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                ebx = (self.m.r8(ecx) as u32);
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                edx = (edx & !0xFF) | (((self.m.r8(ebx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x1C)) as u32)) & 0xFF);
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w8(ebx.wrapping_add(eax.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                edx = self.m.r32(esp.wrapping_add(0xC));
                ebx = self.m.r32(esi.wrapping_add(4));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524330; continue; }
                pc = 0x52438E;
                continue;
            }
            0x52438E => {
                ebp = self.m.r32(esp.wrapping_add(0x20));
                ebx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x524396;
                continue;
            }
            0x524396 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5242F1; continue; }
                pc = 0x5243AD;
                continue;
            }
            0x5243AD => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                ecx = self.m.r32(esi.wrapping_add(0x14));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                ebx = self.m.r32(esp);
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

    /// WA 0x5243c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5243c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5243C0, 0);
        let mut pc = 0x5243C0u32;
        loop {
            match pc {
            0x5243C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x91C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5243FE; continue; }
                pc = 0x5243CC;
                continue;
            }
            0x5243CC => {
                eax = self.m.r32(esp.wrapping_add(8));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x914)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x914), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x914)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x914));
                fl_a = eax; fl_b = 0x64;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5243FE; continue; }
                pc = 0x5243E1;
                continue;
            }
            0x5243E1 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5243E6;
                continue;
            }
            0x5243E6 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5243ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_524240(&mut r) { self.gen_bt.push(0x5243ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5243C0, 0x5243ED);
                let addo = 0xFFFFFF9C;
                { let v = (self.m.r32(esi.wrapping_add(0x914)).wrapping_add(0xFFFFFF9C)); self.m.w32(esi.wrapping_add(0x914), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x914)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x914)); fl_b = 0x64;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5243E6; continue; }
                pc = 0x5243FD;
                continue;
            }
            0x5243FD => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5243FE;
                continue;
            }
            0x5243FE => {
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

    /// WA 0x524410 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_524410(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x524410, 0);
        let mut pc = 0x524410u32;
        loop {
            match pc {
            0x524410 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a != 0 { pc = 0x524422; continue; }
                pc = 0x52441B;
                continue;
            }
            0x52441B => {
                eax = self.m.r32(edi.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x524422 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x18));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x91C), (1));
                ebx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(edi.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524451);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x524451); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524410, 0x524451);
                eax = self.m.r32(edi.wrapping_add(0x18));
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = 8;
                if fl_a != fl_b { pc = 0x524472; continue; }
                pc = 0x52445A;
                continue;
            }
            0x52445A => {
                edx = self.m.r32(eax.wrapping_add(0x18));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524472);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b2beb(&mut r) { self.gen_bt.push(0x524472); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524410, 0x524472);
                pc = 0x524472;
                continue;
            }
            0x524472 => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x524480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_524480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x524480, 0);
        let mut pc = 0x524480u32;
        loop {
            match pc {
            0x524480 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a != fl_b { pc = 0x524497; continue; }
                pc = 0x52448D;
                continue;
            }
            0x52448D => {
                eax = self.m.r32(edi.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x524497 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (ebp));
                if (fl_a as i32) <= 0 { pc = 0x52458A; continue; }
                pc = 0x5244B7;
                continue;
            }
            0x5244B7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5244C0;
                continue;
            }
            0x5244C0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x524579; continue; }
                pc = 0x5244CA;
                continue;
            }
            0x5244CA => {
                pc = 0x5244D0;
                continue;
            }
            0x5244D0 => {
                ebx = self.m.r32(edi.wrapping_add(0x10));
                ecx = ebx;
                edx = self.m.r32(ecx);
                eax = esi.wrapping_add(1);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5244E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5244E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524480, 0x5244E5);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ebx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5244F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5244F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524480, 0x5244F8);
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebx; fl_b = eax;
                ebx = ebx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x10));
                ecx = eax;
                edx = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524512);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x524512); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524480, 0x524512);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524526);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x524526); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524480, 0x524526);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = self.m.r32(edi.wrapping_add(0x18));
                ecx = self.m.r32(ecx);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x40);
                let addo = 0x14;
                ecx = ecx.wrapping_add(0x14);
                fl_a = ecx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                eax = ebx.wrapping_add(ebx.wrapping_mul(2));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524553);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x524553); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524480, 0x524553);
                ebp = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(eax);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524565);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x524565); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524480, 0x524565);
                esi = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5244D0; continue; }
                pc = 0x524575;
                continue;
            }
            0x524575 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x524579;
                continue;
            }
            0x524579 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5244C0; continue; }
                pc = 0x524588;
                continue;
            }
            0x524588 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x52458A;
                continue;
            }
            0x52458A => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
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

    /// WA 0x5245a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5245a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5245A0, 0);
        let mut pc = 0x5245A0u32;
        loop {
            match pc {
            0x5245A0 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                eax = eax.wrapping_mul(0x58);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x20));
                let addo = 0x6A7128;
                eax = eax.wrapping_add(0x6A7128);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebp = eax;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                pc = 0x5245C0;
                continue;
            }
            0x5245C0 => {
                eax = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)));
                ebx = eax.wrapping_add(1);
                pc = 0x5245C7;
                continue;
            }
            0x5245C7 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5245C7; continue; }
                pc = 0x5245D0;
                continue;
            }
            0x5245D0 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)), ((eax & 0xFF)) as u8);
                eax = (eax & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = 0x16;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5245C0; continue; }
                pc = 0x5245E2;
                continue;
            }
            0x5245E2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5245E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5245E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5245A0, 0x5245E8);
                esi = self.m.r32(esp.wrapping_add(0x24));
                ecx = esi.wrapping_add(0x1C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi, (eax));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (0x16));
                pc = 0x524602;
                continue;
            }
            0x524602 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax, (edx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if fl_a <= fl_b { pc = 0x5246A9; continue; }
                pc = 0x52461A;
                continue;
            }
            0x52461A => {
                pc = 0x524620;
                continue;
            }
            0x524620 => {
                ecx = self.m.r32(ebp);
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                esi = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                let addo = 0xFFFFFFFF;
                esi = esi.wrapping_add(0xFFFFFFFF);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 5;
                if fl_a > fl_b { pc = 0x524697; continue; }
                pc = 0x524631;
                continue;
            }
            0x524631 => {
                pc = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x5246E0));
                continue;
            }
            0x524638 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0x23;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524697; continue; }
                pc = 0x524642;
                continue;
            }
            0x524642 => {
                pc = 0x524685;
                continue;
            }
            0x524644 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0x23;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524697; continue; }
                pc = 0x52464E;
                continue;
            }
            0x52464E => {
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((7) & 0xFF);
                if fl_a == fl_b { pc = 0x524697; continue; }
                pc = 0x524654;
                continue;
            }
            0x524654 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((7) & 0xFF);
                if fl_a != fl_b { pc = 0x524654; continue; }
                pc = 0x52465D;
                continue;
            }
            0x52465D => {
                pc = 0x524697;
                continue;
            }
            0x52465F => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0x23;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524697; continue; }
                pc = 0x524669;
                continue;
            }
            0x524669 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((7) & 0xFF);
                if fl_a == fl_b { pc = 0x524697; continue; }
                pc = 0x52466F;
                continue;
            }
            0x52466F => {
                pc = 0x524670;
                continue;
            }
            0x524670 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((7) & 0xFF);
                if fl_a != fl_b { pc = 0x524670; continue; }
                pc = 0x524679;
                continue;
            }
            0x524679 => {
                pc = 0x524697;
                continue;
            }
            0x52467B => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(esp.wrapping_add(0x28)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x524697; continue; }
                pc = 0x524685;
                continue;
            }
            0x524685 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                pc = 0x524688;
                continue;
            }
            0x524688 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(ecx);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                edx = (edx & !0xFF) | (((edx & 0xFF).wrapping_sub(1)) & 0xFF);
                self.m.w8(ebx.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x524697;
                continue;
            }
            0x524697 => {
                edx = (self.m.r8(edi) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524620; continue; }
                pc = 0x5246A5;
                continue;
            }
            0x5246A5 => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x5246A9;
                continue;
            }
            0x5246A9 => {
                let addo = 4;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(4)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                eax = (eax & !0xFF) | (((ebx & 0xFF)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((self.m.r8(esp.wrapping_add(0x18)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF).wrapping_sub((self.m.r8(esp.wrapping_add(0x18)) as u32))) & 0xFF);
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                self.m.w8(edi, ((eax & 0xFF)) as u8);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                if fl_a != fl_b { pc = 0x524602; continue; }
                pc = 0x5246C7;
                continue;
            }
            0x5246C7 => {
                ecx = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5246D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0a97(&mut r) { self.gen_bt.push(0x5246D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5245A0, 0x5246D0);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// GameWorld::InitFeatureFlags 0x524700 (runtime): the version / scheme feature switches
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_524700(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x524700, 0);
        let mut pc = 0x524700u32;
        loop {
            match pc {
            0x524700 => {
                fl_a = esp; fl_b = 0x40;
                esp = esp.wrapping_sub(0x40);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x54));
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52474A; continue; }
                pc = 0x52471A;
                continue;
            }
            0x52471A => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x524720;
                continue;
            }
            0x524720 => {
                ecx = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x39;
                ecx = ecx.wrapping_sub(0x39);
                fl_a = ecx; fl_b = 0x10;
                ecx = (ecx & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7E12), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ebx = (self.m.r8(ecx) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 0x50;
                esi = esi.wrapping_add(0x50);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524720; continue; }
                pc = 0x52474A;
                continue;
            }
            0x52474A => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x448)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524775; continue; }
                pc = 0x52475C;
                continue;
            }
            0x52475C => {
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x48;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524775; continue; }
                pc = 0x524765;
                continue;
            }
            0x524765 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7270)); fl_b = 0;
                if fl_a != fl_b { pc = 0x524775; continue; }
                pc = 0x52476E;
                continue;
            }
            0x52476E => {
                eax = 1;
                pc = 0x524777;
                continue;
            }
            0x524775 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x524777;
                continue;
            }
            0x524777 => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(0x7E1F), ((eax & 0xFF)) as u8);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x21;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5247B1; continue; }
                pc = 0x524795;
                continue;
            }
            0x524795 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x2B;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w8(eax.wrapping_add(0x7E20), ((ecx & 0xFF)) as u8);
                pc = 0x524831;
                continue;
            }
            0x5247B1 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5247EA; continue; }
                pc = 0x5247BA;
                continue;
            }
            0x5247BA => {
                edx = eax;
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5247EA; continue; }
                pc = 0x5247C4;
                continue;
            }
            0x5247C4 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x5247E6; continue; }
                pc = 0x5247CD;
                continue;
            }
            0x5247CD => {
                eax = edx;
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5247EA; continue; }
                pc = 0x5247E6;
                continue;
            }
            0x5247E6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5247ED;
                continue;
            }
            0x5247EA => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5247ED;
                continue;
            }
            0x5247ED => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(0x7E20), ((eax & 0xFF)) as u8);
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E20)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x524831; continue; }
                pc = 0x524808;
                continue;
            }
            0x524808 => {
                { let v = 0x1980; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524812);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x524812); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524700, 0x524812);
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x520), (eax));
                edx = self.m.r32(edi.wrapping_add(0x488));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edx.wrapping_add(0x7E44), (0xFFFFFFFF));
                pc = 0x524831;
                continue;
            }
            0x524831 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x5A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52484C; continue; }
                pc = 0x524843;
                continue;
            }
            0x524843 => {
                self.m.w8(eax.wrapping_add(0x7E21), (1) as u8);
                pc = 0x5248BC;
                continue;
            }
            0x52484C => {
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52485A; continue; }
                pc = 0x524851;
                continue;
            }
            0x524851 => {
                self.m.w8(eax.wrapping_add(0x7E21), (0) as u8);
                pc = 0x5248BC;
                continue;
            }
            0x52485A => {
                fl_a = self.m.r32(ecx.wrapping_add(0x4C)); fl_b = 0x44;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(eax.wrapping_add(0x7E21), ((ecx & 0xFF)) as u8);
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5248BC; continue; }
                pc = 0x524870;
                continue;
            }
            0x524870 => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x52489A; continue; }
                pc = 0x524882;
                continue;
            }
            0x524882 => {
                eax = edx;
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C));
                pc = 0x5248A0;
                continue;
            }
            0x52489A => {
                eax = self.m.r32(eax.wrapping_add(0xDB18));
                pc = 0x5248A0;
                continue;
            }
            0x5248A0 => {
                fl_a = eax; fl_b = 0x44;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5248AE; continue; }
                pc = 0x5248A5;
                continue;
            }
            0x5248A5 => {
                self.m.w8(edx.wrapping_add(0x7E21), (0) as u8);
                pc = 0x5248BC;
                continue;
            }
            0x5248AE => {
                fl_a = eax; fl_b = 0x90;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5248BC; continue; }
                pc = 0x5248B5;
                continue;
            }
            0x5248B5 => {
                self.m.w8(edx.wrapping_add(0x7E21), (1) as u8);
                pc = 0x5248BC;
                continue;
            }
            0x5248BC => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0x82;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5248DF; continue; }
                pc = 0x5248D3;
                continue;
            }
            0x5248D3 => {
                self.m.w8(ecx.wrapping_add(0x7E22), (1) as u8);
                pc = 0x524977;
                continue;
            }
            0x5248DF => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x524915; continue; }
                pc = 0x5248E4;
                continue;
            }
            0x5248E4 => {
                fl_a = edx; fl_b = 0x81;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52490B; continue; }
                pc = 0x5248EC;
                continue;
            }
            0x5248EC => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5248FE; continue; }
                pc = 0x5248F5;
                continue;
            }
            0x5248F5 => {
                fl_a = self.m.r32(eax.wrapping_add(0xDB18)); fl_b = 0x79;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52490B; continue; }
                pc = 0x5248FE;
                continue;
            }
            0x5248FE => {
                eax = 1;
                self.m.w8(ecx.wrapping_add(0x7E22), ((eax & 0xFF)) as u8);
                pc = 0x524977;
                continue;
            }
            0x52490B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ecx.wrapping_add(0x7E22), ((eax & 0xFF)) as u8);
                pc = 0x524977;
                continue;
            }
            0x524915 => {
                fl_a = self.m.r32(eax.wrapping_add(0x4C)); fl_b = 0x79;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(ecx.wrapping_add(0x7E22), ((edx & 0xFF)) as u8);
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524977; continue; }
                pc = 0x52492B;
                continue;
            }
            0x52492B => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x524955; continue; }
                pc = 0x52493D;
                continue;
            }
            0x52493D => {
                eax = edx;
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C));
                pc = 0x52495B;
                continue;
            }
            0x524955 => {
                eax = self.m.r32(eax.wrapping_add(0xDB18));
                pc = 0x52495B;
                continue;
            }
            0x52495B => {
                fl_a = eax; fl_b = 0x79;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524969; continue; }
                pc = 0x524960;
                continue;
            }
            0x524960 => {
                self.m.w8(edx.wrapping_add(0x7E22), (0) as u8);
                pc = 0x524977;
                continue;
            }
            0x524969 => {
                fl_a = eax; fl_b = 0x89;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524977; continue; }
                pc = 0x524970;
                continue;
            }
            0x524970 => {
                self.m.w8(edx.wrapping_add(0x7E22), (1) as u8);
                pc = 0x524977;
                continue;
            }
            0x524977 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5249FE; continue; }
                pc = 0x524985;
                continue;
            }
            0x524985 => {
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x88;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5249FE; continue; }
                pc = 0x524991;
                continue;
            }
            0x524991 => {
                edx = self.m.r32(ecx.wrapping_add(0x4C));
                fl_a = edx; fl_b = 0x6D;
                edx = edx.wrapping_sub(0x6D);
                fl_a = edx; fl_b = 0x1D;
                ecx = (ecx & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                self.m.w8(eax.wrapping_add(0x7E23), ((ecx & 0xFF)) as u8);
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524A5D; continue; }
                pc = 0x5249B0;
                continue;
            }
            0x5249B0 => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x5249DA; continue; }
                pc = 0x5249C2;
                continue;
            }
            0x5249C2 => {
                eax = edx;
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C));
                pc = 0x5249E0;
                continue;
            }
            0x5249DA => {
                eax = self.m.r32(eax.wrapping_add(0xDB18));
                pc = 0x5249E0;
                continue;
            }
            0x5249E0 => {
                fl_a = eax; fl_b = 0x6D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5249EE; continue; }
                pc = 0x5249E5;
                continue;
            }
            0x5249E5 => {
                self.m.w8(edx.wrapping_add(0x7E23), (0) as u8);
                pc = 0x524A05;
                continue;
            }
            0x5249EE => {
                fl_a = eax; fl_b = 0x8A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524A05; continue; }
                pc = 0x5249F5;
                continue;
            }
            0x5249F5 => {
                self.m.w8(edx.wrapping_add(0x7E23), (1) as u8);
                pc = 0x524A05;
                continue;
            }
            0x5249FE => {
                self.m.w8(eax.wrapping_add(0x7E23), (0) as u8);
                pc = 0x524A05;
                continue;
            }
            0x524A05 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524A5D; continue; }
                pc = 0x524A0E;
                continue;
            }
            0x524A0E => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524A5D; continue; }
                pc = 0x524A1C;
                continue;
            }
            0x524A1C => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x524A49; continue; }
                pc = 0x524A25;
                continue;
            }
            0x524A25 => {
                eax = edx;
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x68;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(edx.wrapping_add(0x7E24), ((eax & 0xFF)) as u8);
                pc = 0x524A6A;
                continue;
            }
            0x524A49 => {
                eax = self.m.r32(eax.wrapping_add(0xDB18));
                fl_a = eax; fl_b = 0x68;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(edx.wrapping_add(0x7E24), ((eax & 0xFF)) as u8);
                pc = 0x524A6A;
                continue;
            }
            0x524A5D => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w8(ecx.wrapping_add(0x7E24), (1) as u8);
                pc = 0x524A6A;
                continue;
            }
            0x524A6A => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0xB6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524A8D; continue; }
                pc = 0x524A81;
                continue;
            }
            0x524A81 => {
                self.m.w8(ecx.wrapping_add(0x7E25), (1) as u8);
                pc = 0x524B39;
                continue;
            }
            0x524A8D => {
                fl_a = edx; fl_b = 0xAF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524AA1; continue; }
                pc = 0x524A95;
                continue;
            }
            0x524A95 => {
                self.m.w8(ecx.wrapping_add(0x7E25), (0) as u8);
                pc = 0x524B39;
                continue;
            }
            0x524AA1 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x524AD2; continue; }
                pc = 0x524AA6;
                continue;
            }
            0x524AA6 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524AC5; continue; }
                pc = 0x524AAF;
                continue;
            }
            0x524AAF => {
                fl_a = self.m.r32(eax.wrapping_add(0xDB18)); fl_b = 0xB4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524AC5; continue; }
                pc = 0x524ABB;
                continue;
            }
            0x524ABB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ecx.wrapping_add(0x7E25), ((eax & 0xFF)) as u8);
                pc = 0x524B39;
                continue;
            }
            0x524AC5 => {
                eax = 1;
                self.m.w8(ecx.wrapping_add(0x7E25), ((eax & 0xFF)) as u8);
                pc = 0x524B39;
                continue;
            }
            0x524AD2 => {
                fl_a = self.m.r32(eax.wrapping_add(0x4C)); fl_b = 0xB4;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(ecx.wrapping_add(0x7E25), ((edx & 0xFF)) as u8);
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524B39; continue; }
                pc = 0x524AEB;
                continue;
            }
            0x524AEB => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x524B15; continue; }
                pc = 0x524AFD;
                continue;
            }
            0x524AFD => {
                eax = edx;
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C));
                pc = 0x524B1B;
                continue;
            }
            0x524B15 => {
                eax = self.m.r32(eax.wrapping_add(0xDB18));
                pc = 0x524B1B;
                continue;
            }
            0x524B1B => {
                fl_a = eax; fl_b = 0xB4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524B2B; continue; }
                pc = 0x524B22;
                continue;
            }
            0x524B22 => {
                self.m.w8(edx.wrapping_add(0x7E25), (0) as u8);
                pc = 0x524B39;
                continue;
            }
            0x524B2B => {
                fl_a = eax; fl_b = 0xB7;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524B39; continue; }
                pc = 0x524B32;
                continue;
            }
            0x524B32 => {
                self.m.w8(edx.wrapping_add(0x7E25), (1) as u8);
                pc = 0x524B39;
                continue;
            }
            0x524B39 => {
                esi = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x524B65; continue; }
                pc = 0x524B48;
                continue;
            }
            0x524B48 => {
                edx = self.m.r32(ecx.wrapping_add(0xDB18));
                fl_a = edx; fl_b = 0xD9;
                edx = edx.wrapping_sub(0xD9);
                fl_a = edx; fl_b = 5;
                eax = (eax & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                self.m.w8(esi.wrapping_add(0x7E26), ((eax & 0xFF)) as u8);
                pc = 0x524C24;
                continue;
            }
            0x524B65 => {
                eax = (eax & 0xFF);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x524BB6; continue; }
                pc = 0x524B70;
                continue;
            }
            0x524B70 => {
                ebp = ecx.wrapping_add(0x4C);
                edx = ebp;
                pc = 0x524B75;
                continue;
            }
            0x524B75 => {
                ecx = self.m.r32(edx);
                fl_a = ecx; fl_b = 0xD9;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524B84; continue; }
                pc = 0x524B7F;
                continue;
            }
            0x524B7F => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x524B8F;
                continue;
            }
            0x524B84 => {
                fl_a = ecx; fl_b = 0xDE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524B8F; continue; }
                pc = 0x524B8C;
                continue;
            }
            0x524B8C => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x524B8F;
                continue;
            }
            0x524B8F => {
                let addo = 0x50;
                edx = edx.wrapping_add(0x50);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x524B75; continue; }
                pc = 0x524B97;
                continue;
            }
            0x524B97 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x524BB6; continue; }
                pc = 0x524B9B;
                continue;
            }
            0x524B9B => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x524BB8; continue; }
                pc = 0x524B9F;
                continue;
            }
            0x524B9F => {
                ecx = self.m.r32(ebp);
                fl_a = ecx; fl_b = 0xD9;
                ecx = ecx.wrapping_sub(0xD9);
                fl_a = ecx; fl_b = 5;
                edx = (edx & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                self.m.w8(esi.wrapping_add(0x7E26), ((edx & 0xFF)) as u8);
                pc = 0x524BC1;
                continue;
            }
            0x524BB6 => {
                fl_a = edi & edi; fl_b = 0;
                pc = 0x524BB8;
                continue;
            }
            0x524BB8 => {
                eax = (eax & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                self.m.w8(esi.wrapping_add(0x7E26), ((eax & 0xFF)) as u8);
                pc = 0x524BC1;
                continue;
            }
            0x524BC1 => {
                ecx = self.m.r32(esp.wrapping_add(0x54));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524C24; continue; }
                pc = 0x524BCE;
                continue;
            }
            0x524BCE => {
                edx = ecx;
                edx = self.m.r32(edx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x524C00; continue; }
                pc = 0x524BE2;
                continue;
            }
            0x524BE2 => {
                eax = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C));
                pc = 0x524C06;
                continue;
            }
            0x524C00 => {
                eax = self.m.r32(eax.wrapping_add(0xDB18));
                pc = 0x524C06;
                continue;
            }
            0x524C06 => {
                fl_a = eax; fl_b = 0xD9;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524C16; continue; }
                pc = 0x524C0D;
                continue;
            }
            0x524C0D => {
                self.m.w8(edx.wrapping_add(0x7E26), (0) as u8);
                pc = 0x524C24;
                continue;
            }
            0x524C16 => {
                fl_a = eax; fl_b = 0xDE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524C24; continue; }
                pc = 0x524C1D;
                continue;
            }
            0x524C1D => {
                self.m.w8(edx.wrapping_add(0x7E26), (1) as u8);
                pc = 0x524C24;
                continue;
            }
            0x524C24 => {
                esi = self.m.r32(esp.wrapping_add(0x54));
                ebp = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ebp.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x524C42; continue; }
                pc = 0x524C37;
                continue;
            }
            0x524C37 => {
                self.m.w8(ebp.wrapping_add(0x7E27), ((eax & 0xFF)) as u8);
                pc = 0x524D0D;
                continue;
            }
            0x524C42 => {
                eax = (eax & 0xFF);
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x524C83; continue; }
                pc = 0x524C4D;
                continue;
            }
            0x524C4D => {
                ecx = edx.wrapping_add(0x50);
                esi = eax;
                pc = 0x524C52;
                continue;
            }
            0x524C52 => {
                eax = self.m.r32(ecx.wrapping_sub(4));
                fl_a = eax; fl_b = 0xFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524C77; continue; }
                pc = 0x524C5C;
                continue;
            }
            0x524C5C => {
                fl_a = eax; fl_b = 0xDE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524C74; continue; }
                pc = 0x524C63;
                continue;
            }
            0x524C63 => {
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x524C6F; continue; }
                pc = 0x524C6A;
                continue;
            }
            0x524C6A => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x524C77;
                continue;
            }
            0x524C6F => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x524C77; continue; }
                pc = 0x524C74;
                continue;
            }
            0x524C74 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x524C77;
                continue;
            }
            0x524C77 => {
                let addo = 0x50;
                ecx = ecx.wrapping_add(0x50);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x524C52; continue; }
                pc = 0x524C7F;
                continue;
            }
            0x524C7F => {
                esi = self.m.r32(esp.wrapping_add(0x54));
                pc = 0x524C83;
                continue;
            }
            0x524C83 => {
                eax = self.m.r32(edx.wrapping_add(0x4C));
                fl_a = eax; fl_b = 0xFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524C9A; continue; }
                pc = 0x524C8D;
                continue;
            }
            0x524C8D => {
                fl_a = ebx; fl_b = edi;
                edx = (edx & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                self.m.w8(ebp.wrapping_add(0x7E27), ((edx & 0xFF)) as u8);
                pc = 0x524CC1;
                continue;
            }
            0x524C9A => {
                fl_a = eax; fl_b = 0xDE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524CB9; continue; }
                pc = 0x524CA1;
                continue;
            }
            0x524CA1 => {
                eax = self.m.r32(edx.wrapping_add(0x50));
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x524CB2; continue; }
                pc = 0x524CA9;
                continue;
            }
            0x524CA9 => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x524CB9; continue; }
                pc = 0x524CAE;
                continue;
            }
            0x524CAE => {
                fl_a = ebx; fl_b = edi;
                if fl_a <= fl_b { pc = 0x524CB9; continue; }
                pc = 0x524CB2;
                continue;
            }
            0x524CB2 => {
                eax = 1;
                pc = 0x524CBB;
                continue;
            }
            0x524CB9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x524CBB;
                continue;
            }
            0x524CBB => {
                self.m.w8(ebp.wrapping_add(0x7E27), ((eax & 0xFF)) as u8);
                pc = 0x524CC1;
                continue;
            }
            0x524CC1 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524D0D; continue; }
                pc = 0x524CCA;
                continue;
            }
            0x524CCA => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x524D0D; continue; }
                pc = 0x524CDC;
                continue;
            }
            0x524CDC => {
                ecx = edx;
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x4C)); fl_b = 0xDE;
                ecx = self.m.r32(eax.wrapping_add(0x50));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524D0D; continue; }
                pc = 0x524CFC;
                continue;
            }
            0x524CFC => {
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x524D0D; continue; }
                pc = 0x524D01;
                continue;
            }
            0x524D01 => {
                fl_a = ecx; fl_b = 3;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w8(edx.wrapping_add(0x7E27), ((eax & 0xFF)) as u8);
                pc = 0x524D0D;
                continue;
            }
            0x524D0D => {
                ebx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ebx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x54;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524D2D; continue; }
                pc = 0x524D21;
                continue;
            }
            0x524D21 => {
                self.m.w8(ebx.wrapping_add(0x7E28), (0) as u8);
                pc = 0x524DE3;
                continue;
            }
            0x524D2D => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x524D44; continue; }
                pc = 0x524D33;
                continue;
            }
            0x524D33 => {
                fl_a = ecx; fl_b = 0x53;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w8(ebx.wrapping_add(0x7E28), ((ecx & 0xFF)) as u8);
                pc = 0x524DE3;
                continue;
            }
            0x524D44 => {
                ecx = eax.wrapping_add(0x4C);
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x130;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524D8B; continue; }
                pc = 0x524D50;
                continue;
            }
            0x524D50 => {
                eax = (edx & 0xFF);
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x524D7E; continue; }
                pc = 0x524D5B;
                continue;
            }
            0x524D5B => {
                edx = eax;
                pc = 0x524D60;
                continue;
            }
            0x524D60 => {
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x130;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524D76; continue; }
                pc = 0x524D69;
                continue;
            }
            0x524D69 => {
                fl_a = eax; fl_b = 0x3A;
                if fl_a != fl_b { pc = 0x524D73; continue; }
                pc = 0x524D6E;
                continue;
            }
            0x524D6E => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x524D76;
                continue;
            }
            0x524D73 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x524D76;
                continue;
            }
            0x524D76 => {
                let addo = 0x50;
                ecx = ecx.wrapping_add(0x50);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x524D60; continue; }
                pc = 0x524D7E;
                continue;
            }
            0x524D7E => {
                fl_a = edi; fl_b = esi;
                edx = (edx & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                self.m.w8(ebx.wrapping_add(0x7E28), ((edx & 0xFF)) as u8);
                pc = 0x524D97;
                continue;
            }
            0x524D8B => {
                fl_a = eax; fl_b = 0x3A;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w8(ebx.wrapping_add(0x7E28), ((eax & 0xFF)) as u8);
                pc = 0x524D97;
                continue;
            }
            0x524D97 => {
                ecx = self.m.r32(esp.wrapping_add(0x54));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524DE3; continue; }
                pc = 0x524DA4;
                continue;
            }
            0x524DA4 => {
                edx = ecx;
                edx = self.m.r32(edx.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x524DC2; continue; }
                pc = 0x524DB9;
                continue;
            }
            0x524DB9 => {
                self.m.w8(edx.wrapping_add(0x7E28), (0) as u8);
                pc = 0x524DE3;
                continue;
            }
            0x524DC2 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x130;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524DE3; continue; }
                pc = 0x524DD7;
                continue;
            }
            0x524DD7 => {
                fl_a = ecx; fl_b = 0x3A;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w8(edx.wrapping_add(0x7E28), ((ecx & 0xFF)) as u8);
                pc = 0x524DE3;
                continue;
            }
            0x524DE3 => {
                edx = self.m.r32(esp.wrapping_add(0x54));
                ebp = self.m.r32(edx.wrapping_add(0x488));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x103;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524E0A; continue; }
                pc = 0x524DFE;
                continue;
            }
            0x524DFE => {
                self.m.w8(ebp.wrapping_add(0x7E29), (0) as u8);
                pc = 0x524F22;
                continue;
            }
            0x524E0A => {
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524E1B; continue; }
                pc = 0x524E0F;
                continue;
            }
            0x524E0F => {
                self.m.w8(ebp.wrapping_add(0x7E29), (1) as u8);
                pc = 0x524F22;
                continue;
            }
            0x524E1B => {
                ebx = (ebx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x524E57; continue; }
                pc = 0x524E21;
                continue;
            }
            0x524E21 => {
                fl_a = (((self.m.r8(edx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x524E4A; continue; }
                pc = 0x524E29;
                continue;
            }
            0x524E29 => {
                edx = self.m.r32(eax.wrapping_add(0xDB18));
                edx = edx ^ 1;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x171;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524E4A; continue; }
                pc = 0x524E3A;
                continue;
            }
            0x524E3A => {
                eax = 1;
                self.m.w8(ebp.wrapping_add(0x7E29), ((eax & 0xFF)) as u8);
                pc = 0x524F22;
                continue;
            }
            0x524E4A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ebp.wrapping_add(0x7E29), ((eax & 0xFF)) as u8);
                pc = 0x524F22;
                continue;
            }
            0x524E57 => {
                edx = self.m.r32(eax.wrapping_add(0x4C));
                ecx = eax.wrapping_add(0x4C);
                esi = edx;
                esi = esi ^ 1;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0x171;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524EA7; continue; }
                pc = 0x524E6A;
                continue;
            }
            0x524E6A => {
                eax = (ebx & 0xFF);
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x524EA0; continue; }
                pc = 0x524E75;
                continue;
            }
            0x524E75 => {
                edx = eax;
                pc = 0x524E77;
                continue;
            }
            0x524E77 => {
                eax = self.m.r32(ecx);
                ebx = eax;
                ebx = ebx ^ 1;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = 0x171;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524E98; continue; }
                pc = 0x524E86;
                continue;
            }
            0x524E86 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x524E95; continue; }
                pc = 0x524E8A;
                continue;
            }
            0x524E8A => {
                fl_a = self.m.r32(ecx.wrapping_sub(4)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524E95; continue; }
                pc = 0x524E90;
                continue;
            }
            0x524E90 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x524E98;
                continue;
            }
            0x524E95 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x524E98;
                continue;
            }
            0x524E98 => {
                let addo = 0x50;
                ecx = ecx.wrapping_add(0x50);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x524E77; continue; }
                pc = 0x524EA0;
                continue;
            }
            0x524EA0 => {
                fl_a = esi; fl_b = edi;
                eax = (eax & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                pc = 0x524EBA;
                continue;
            }
            0x524EA7 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x524EB5; continue; }
                pc = 0x524EAB;
                continue;
            }
            0x524EAB => {
                fl_a = self.m.r32(eax.wrapping_add(0x48)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524EB5; continue; }
                pc = 0x524EB1;
                continue;
            }
            0x524EB1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x524EBA;
                continue;
            }
            0x524EB5 => {
                eax = 1;
                pc = 0x524EBA;
                continue;
            }
            0x524EBA => {
                ecx = self.m.r32(esp.wrapping_add(0x54));
                self.m.w8(ebp.wrapping_add(0x7E29), ((eax & 0xFF)) as u8);
                fl_a = (((self.m.r8(ecx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x524F22; continue; }
                pc = 0x524ECD;
                continue;
            }
            0x524ECD => {
                edx = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x524EE9; continue; }
                pc = 0x524EE0;
                continue;
            }
            0x524EE0 => {
                self.m.w8(edx.wrapping_add(0x7E29), (1) as u8);
                pc = 0x524F22;
                continue;
            }
            0x524EE9 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = edx;
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x4C));
                esi = eax;
                esi = esi ^ 1;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0x171;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524F22; continue; }
                pc = 0x524F09;
                continue;
            }
            0x524F09 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x524F17; continue; }
                pc = 0x524F0D;
                continue;
            }
            0x524F0D => {
                fl_a = self.m.r32(ecx.wrapping_add(0x48)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524F17; continue; }
                pc = 0x524F13;
                continue;
            }
            0x524F13 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x524F1C;
                continue;
            }
            0x524F17 => {
                eax = 1;
                pc = 0x524F1C;
                continue;
            }
            0x524F1C => {
                self.m.w8(edx.wrapping_add(0x7E29), ((eax & 0xFF)) as u8);
                pc = 0x524F22;
                continue;
            }
            0x524F22 => {
                edx = self.m.r32(esp.wrapping_add(0x54));
                ebp = self.m.r32(edx.wrapping_add(0x488));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x10A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524F4B; continue; }
                pc = 0x524F3D;
                continue;
            }
            0x524F3D => {
                self.m.w8(ebp.wrapping_add(0x7E2A), (0) as u8);
                ebx = edx;
                pc = 0x525068;
                continue;
            }
            0x524F4B => {
                fl_a = ecx; fl_b = 0x34;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524F5E; continue; }
                pc = 0x524F50;
                continue;
            }
            0x524F50 => {
                self.m.w8(ebp.wrapping_add(0x7E2A), (1) as u8);
                ebx = edx;
                pc = 0x525068;
                continue;
            }
            0x524F5E => {
                ebx = (ebx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x524F9E; continue; }
                pc = 0x524F64;
                continue;
            }
            0x524F64 => {
                fl_a = self.m.r32(eax.wrapping_add(0xDB14)); fl_b = 0xF;
                if fl_a == fl_b { pc = 0x524F8C; continue; }
                pc = 0x524F6D;
                continue;
            }
            0x524F6D => {
                eax = self.m.r32(eax.wrapping_add(0xDB18));
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                fl_a = eax; fl_b = 0x16C;
                if fl_a < fl_b { pc = 0x524F8C; continue; }
                pc = 0x524F7D;
                continue;
            }
            0x524F7D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ebp.wrapping_add(0x7E2A), ((eax & 0xFF)) as u8);
                ebx = edx;
                pc = 0x525068;
                continue;
            }
            0x524F8C => {
                eax = 1;
                self.m.w8(ebp.wrapping_add(0x7E2A), ((eax & 0xFF)) as u8);
                ebx = edx;
                pc = 0x525068;
                continue;
            }
            0x524F9E => {
                ecx = self.m.r32(eax.wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x172;
                edx = eax.wrapping_add(0x4C);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x524FF1; continue; }
                pc = 0x524FAC;
                continue;
            }
            0x524FAC => {
                ecx = (ebx & 0xFF);
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x524FE4; continue; }
                pc = 0x524FB7;
                continue;
            }
            0x524FB7 => {
                eax = edx;
                edx = ecx;
                ebx = edi.wrapping_add(0x34);
                pc = 0x524FC0;
                continue;
            }
            0x524FC0 => {
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = 0x172;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524FDC; continue; }
                pc = 0x524FCA;
                continue;
            }
            0x524FCA => {
                fl_a = ecx; fl_b = 6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524FD9; continue; }
                pc = 0x524FCF;
                continue;
            }
            0x524FCF => {
                fl_a = self.m.r32(eax.wrapping_sub(4)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524FD9; continue; }
                pc = 0x524FD4;
                continue;
            }
            0x524FD4 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x524FDC;
                continue;
            }
            0x524FD9 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x524FDC;
                continue;
            }
            0x524FDC => {
                let addo = 0x50;
                eax = eax.wrapping_add(0x50);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x524FC0; continue; }
                pc = 0x524FE4;
                continue;
            }
            0x524FE4 => {
                fl_a = esi; fl_b = edi;
                ecx = (ecx & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                self.m.w8(ebp.wrapping_add(0x7E2A), ((ecx & 0xFF)) as u8);
                pc = 0x52500B;
                continue;
            }
            0x524FF1 => {
                fl_a = ecx; fl_b = 6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525000; continue; }
                pc = 0x524FF6;
                continue;
            }
            0x524FF6 => {
                fl_a = self.m.r32(eax.wrapping_add(0x48)); fl_b = 0x34;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525000; continue; }
                pc = 0x524FFC;
                continue;
            }
            0x524FFC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x525005;
                continue;
            }
            0x525000 => {
                eax = 1;
                pc = 0x525005;
                continue;
            }
            0x525005 => {
                self.m.w8(ebp.wrapping_add(0x7E2A), ((eax & 0xFF)) as u8);
                pc = 0x52500B;
                continue;
            }
            0x52500B => {
                ebx = self.m.r32(esp.wrapping_add(0x54));
                fl_a = (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525068; continue; }
                pc = 0x525018;
                continue;
            }
            0x525018 => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x525034; continue; }
                pc = 0x52502B;
                continue;
            }
            0x52502B => {
                self.m.w8(edx.wrapping_add(0x7E2A), (0) as u8);
                pc = 0x525068;
                continue;
            }
            0x525034 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = edx;
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x172;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525068; continue; }
                pc = 0x52504E;
                continue;
            }
            0x52504E => {
                fl_a = eax; fl_b = 6;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52505D; continue; }
                pc = 0x525053;
                continue;
            }
            0x525053 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x48)); fl_b = 0x34;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52505D; continue; }
                pc = 0x525059;
                continue;
            }
            0x525059 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x525062;
                continue;
            }
            0x52505D => {
                eax = 1;
                pc = 0x525062;
                continue;
            }
            0x525062 => {
                self.m.w8(edx.wrapping_add(0x7E2A), ((eax & 0xFF)) as u8);
                pc = 0x525068;
                continue;
            }
            0x525068 => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w8(ecx.wrapping_add(0x7E2C), (7) as u8);
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xD9;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525098; continue; }
                pc = 0x52508A;
                continue;
            }
            0x52508A => {
                ecx = edx;
                self.m.w8(ecx.wrapping_add(0x7E2B), (1) as u8);
                pc = 0x525223;
                continue;
            }
            0x525098 => {
                esi = edx;
                eax = self.m.r32(esi.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5250E0; continue; }
                pc = 0x5250A3;
                continue;
            }
            0x5250A3 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xD2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5250D3; continue; }
                pc = 0x5250AF;
                continue;
            }
            0x5250AF => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5250C3; continue; }
                pc = 0x5250B7;
                continue;
            }
            0x5250B7 => {
                fl_a = self.m.r32(eax.wrapping_add(0xDB18)); fl_b = 0xDE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5250D3; continue; }
                pc = 0x5250C3;
                continue;
            }
            0x5250C3 => {
                eax = 1;
                self.m.w8(esi.wrapping_add(0x7E2B), ((eax & 0xFF)) as u8);
                pc = 0x525223;
                continue;
            }
            0x5250D3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(esi.wrapping_add(0x7E2B), ((eax & 0xFF)) as u8);
                pc = 0x525223;
                continue;
            }
            0x5250E0 => {
                ecx = self.m.r32(eax.wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x215;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52518F; continue; }
                pc = 0x5250EF;
                continue;
            }
            0x5250EF => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w8(esp.wrapping_add(0x1C), ((ecx & 0xFF)) as u8);
                self.m.w32(esp.wrapping_add(0x1D), (ecx));
                self.m.w32(esp.wrapping_add(0x21), (ecx));
                if fl_a == 0 { pc = 0x525170; continue; }
                pc = 0x52510D;
                continue;
            }
            0x52510D => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x525110;
                continue;
            }
            0x525110 => {
                ecx = self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x215;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525130; continue; }
                pc = 0x52511C;
                continue;
            }
            0x52511C => {
                fl_a = ecx; fl_b = 0xDE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52512B; continue; }
                pc = 0x525124;
                continue;
            }
            0x525124 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x525130;
                continue;
            }
            0x52512B => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                pc = 0x525130;
                continue;
            }
            0x525130 => {
                fl_a = ecx; fl_b = 0xDE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525156; continue; }
                pc = 0x525138;
                continue;
            }
            0x525138 => {
                eax = self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x50));
                fl_a = eax; fl_b = 9;
                if fl_a >= fl_b { pc = 0x525156; continue; }
                pc = 0x525141;
                continue;
            }
            0x525141 => {
                let addo = ((1) & 0xFF);
                { let v = ((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1C)) as u32).wrapping_add(1)) as u8; self.m.w8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1C), v); }
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = addo;
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x1C)) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a >= fl_b { pc = 0x525156; continue; }
                pc = 0x52514E;
                continue;
            }
            0x52514E => {
                ebx = (ebx & !0xFF) | (((ecx & 0xFF)) & 0xFF);
                self.m.w8(esi.wrapping_add(0x7E2C), ((eax & 0xFF)) as u8);
                pc = 0x525156;
                continue;
            }
            0x525156 => {
                edx = self.m.r32(esp.wrapping_add(0x54));
                esi = self.m.r32(edx.wrapping_add(0x488));
                eax = self.m.r32(esi.wrapping_add(0x24));
                ecx = (self.m.r8(eax) as u32);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 0x50;
                edi = edi.wrapping_add(0x50);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525110; continue; }
                pc = 0x525170;
                continue;
            }
            0x525170 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = edx;
                ecx = self.m.r32(esp.wrapping_add(0x54));
                edx = self.m.r32(ecx.wrapping_add(0x488));
                eax = (eax & !0xFF) | (((fl_a >= fl_b) as u32) & 0xFF);
                self.m.w8(edx.wrapping_add(0x7E2B), ((eax & 0xFF)) as u8);
                ebx = ecx;
                pc = 0x5251BD;
                continue;
            }
            0x52518F => {
                fl_a = ecx; fl_b = 0xDE;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                ecx = esi;
                self.m.w8(ecx.wrapping_add(0x7E2B), ((eax & 0xFF)) as u8);
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0x50)); fl_b = 9;
                if fl_a >= fl_b { pc = 0x5251BD; continue; }
                pc = 0x5251AF;
                continue;
            }
            0x5251AF => {
                eax = edx;
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x50)) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(0x7E2C), ((edx & 0xFF)) as u8);
                pc = 0x5251BD;
                continue;
            }
            0x5251BD => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525223; continue; }
                pc = 0x5251C6;
                continue;
            }
            0x5251C6 => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x5251E2; continue; }
                pc = 0x5251D9;
                continue;
            }
            0x5251D9 => {
                self.m.w8(edx.wrapping_add(0x7E2B), (0) as u8);
                pc = 0x525223;
                continue;
            }
            0x5251E2 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x215;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525223; continue; }
                pc = 0x5251F7;
                continue;
            }
            0x5251F7 => {
                fl_a = ecx; fl_b = 0xDE;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(edx.wrapping_add(0x7E2B), ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x50)); fl_b = 9;
                if fl_a >= fl_b { pc = 0x525223; continue; }
                pc = 0x525216;
                continue;
            }
            0x525216 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x50)) as u32)) & 0xFF);
                self.m.w8(ecx.wrapping_add(0x7E2C), ((eax & 0xFF)) as u8);
                pc = 0x525223;
                continue;
            }
            0x525223 => {
                ebp = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xA8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525244; continue; }
                pc = 0x525238;
                continue;
            }
            0x525238 => {
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w8(ecx.wrapping_add(0xC), (0) as u8);
                pc = 0x525346;
                continue;
            }
            0x525244 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52527B; continue; }
                pc = 0x52524A;
                continue;
            }
            0x52524A => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52526E; continue; }
                pc = 0x525252;
                continue;
            }
            0x525252 => {
                fl_a = self.m.r32(eax.wrapping_add(0xDB18)); fl_b = 0x99;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52526E; continue; }
                pc = 0x52525E;
                continue;
            }
            0x52525E => {
                edx = self.m.r32(ebp.wrapping_add(0x18));
                eax = 1;
                self.m.w8(edx.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                pc = 0x525346;
                continue;
            }
            0x52526E => {
                edx = self.m.r32(ebp.wrapping_add(0x18));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(edx.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                pc = 0x525346;
                continue;
            }
            0x52527B => {
                ecx = eax.wrapping_add(0x4C);
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x215;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5252D2; continue; }
                pc = 0x525287;
                continue;
            }
            0x525287 => {
                eax = (edx & 0xFF);
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5252CB; continue; }
                pc = 0x525292;
                continue;
            }
            0x525292 => {
                edx = eax;
                pc = 0x525294;
                continue;
            }
            0x525294 => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 8;
                if fl_a != fl_b { pc = 0x5252C3; continue; }
                pc = 0x52529A;
                continue;
            }
            0x52529A => {
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x215;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5252C3; continue; }
                pc = 0x5252A3;
                continue;
            }
            0x5252A3 => {
                fl_a = eax; fl_b = 0x177;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5252AF; continue; }
                pc = 0x5252AA;
                continue;
            }
            0x5252AA => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x5252C3;
                continue;
            }
            0x5252AF => {
                fl_a = eax; fl_b = 0x99;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5252C0; continue; }
                pc = 0x5252B6;
                continue;
            }
            0x5252B6 => {
                fl_a = eax; fl_b = 0x33;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5252C0; continue; }
                pc = 0x5252BB;
                continue;
            }
            0x5252BB => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x5252C3;
                continue;
            }
            0x5252C0 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x5252C3;
                continue;
            }
            0x5252C3 => {
                let addo = 0x50;
                ecx = ecx.wrapping_add(0x50);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x525294; continue; }
                pc = 0x5252CB;
                continue;
            }
            0x5252CB => {
                fl_a = edi; fl_b = esi;
                eax = (eax & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                pc = 0x5252EB;
                continue;
            }
            0x5252D2 => {
                fl_a = eax; fl_b = 0x177;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5252E2; continue; }
                pc = 0x5252D9;
                continue;
            }
            0x5252D9 => {
                edx = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w8(edx.wrapping_add(0xC), (1) as u8);
                pc = 0x5252F1;
                continue;
            }
            0x5252E2 => {
                let addo = 0xFFFFFFCD;
                eax = eax.wrapping_add(0xFFFFFFCD);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x66;
                eax = (eax & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                pc = 0x5252EB;
                continue;
            }
            0x5252EB => {
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w8(ecx.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                pc = 0x5252F1;
                continue;
            }
            0x5252F1 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525346; continue; }
                pc = 0x5252FA;
                continue;
            }
            0x5252FA => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x525316; continue; }
                pc = 0x52530D;
                continue;
            }
            0x52530D => {
                edx = self.m.r32(edx.wrapping_add(0x18));
                self.m.w8(edx.wrapping_add(0xC), (0) as u8);
                pc = 0x525346;
                continue;
            }
            0x525316 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x215;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525346; continue; }
                pc = 0x52532A;
                continue;
            }
            0x52532A => {
                fl_a = eax; fl_b = 0x177;
                ecx = self.m.r32(edx.wrapping_add(0x18));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52533A; continue; }
                pc = 0x525334;
                continue;
            }
            0x525334 => {
                self.m.w8(ecx.wrapping_add(0xC), (1) as u8);
                pc = 0x525346;
                continue;
            }
            0x52533A => {
                let addo = 0xFFFFFFCD;
                eax = eax.wrapping_add(0xFFFFFFCD);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x66;
                eax = (eax & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                self.m.w8(ecx.wrapping_add(0xC), ((eax & 0xFF)) as u8);
                pc = 0x525346;
                continue;
            }
            0x525346 => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                fl_a = (((self.m.r8(edx.wrapping_add(0x7E2B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52537C; continue; }
                pc = 0x525355;
                continue;
            }
            0x525355 => {
                ecx = edx;
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edx = (self.m.r8(eax.wrapping_add(0xC)) as u32);
                eax = self.m.r32(ecx.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0xD778));
                eax = (((self.m.r8(ecx.wrapping_add(0x7E2C)) as u32) as u8 as i8 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x550;
                ecx = ecx.wrapping_add(0x550);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52537C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5245a0(&mut r) { self.gen_bt.push(0x52537C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x524700, 0x52537C);
                pc = 0x52537C;
                continue;
            }
            0x52537C => {
                ebp = self.m.r32(esp.wrapping_add(0x54));
                ebx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x149;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5253A1; continue; }
                pc = 0x525395;
                continue;
            }
            0x525395 => {
                self.m.w8(ebx.wrapping_add(0x7E2D), (0) as u8);
                pc = 0x525479;
                continue;
            }
            0x5253A1 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5253DC; continue; }
                pc = 0x5253A7;
                continue;
            }
            0x5253A7 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5253CF; continue; }
                pc = 0x5253AF;
                continue;
            }
            0x5253AF => {
                eax = self.m.r32(eax.wrapping_add(0xDB18));
                fl_a = eax; fl_b = 0x1FB;
                eax = eax.wrapping_sub(0x1FB);
                fl_a = eax; fl_b = 0x28;
                if fl_a >= fl_b { pc = 0x5253CF; continue; }
                pc = 0x5253BF;
                continue;
            }
            0x5253BF => {
                eax = 1;
                self.m.w8(ebx.wrapping_add(0x7E2D), ((eax & 0xFF)) as u8);
                pc = 0x525479;
                continue;
            }
            0x5253CF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ebx.wrapping_add(0x7E2D), ((eax & 0xFF)) as u8);
                pc = 0x525479;
                continue;
            }
            0x5253DC => {
                ecx = eax.wrapping_add(0x4C);
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x223;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525422; continue; }
                pc = 0x5253E8;
                continue;
            }
            0x5253E8 => {
                eax = (edx & 0xFF);
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x525415; continue; }
                pc = 0x5253F3;
                continue;
            }
            0x5253F3 => {
                edx = eax;
                pc = 0x5253F5;
                continue;
            }
            0x5253F5 => {
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x223;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52540D; continue; }
                pc = 0x5253FE;
                continue;
            }
            0x5253FE => {
                fl_a = eax; fl_b = 0x1FB;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52540A; continue; }
                pc = 0x525405;
                continue;
            }
            0x525405 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x52540D;
                continue;
            }
            0x52540A => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x52540D;
                continue;
            }
            0x52540D => {
                let addo = 0x50;
                ecx = ecx.wrapping_add(0x50);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5253F5; continue; }
                pc = 0x525415;
                continue;
            }
            0x525415 => {
                fl_a = edi; fl_b = esi;
                ecx = (ecx & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                self.m.w8(ebx.wrapping_add(0x7E2D), ((ecx & 0xFF)) as u8);
                pc = 0x525430;
                continue;
            }
            0x525422 => {
                fl_a = eax; fl_b = 0x1FB;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(ebx.wrapping_add(0x7E2D), ((edx & 0xFF)) as u8);
                pc = 0x525430;
                continue;
            }
            0x525430 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525479; continue; }
                pc = 0x525439;
                continue;
            }
            0x525439 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x525455; continue; }
                pc = 0x52544C;
                continue;
            }
            0x52544C => {
                self.m.w8(edx.wrapping_add(0x7E2D), (0) as u8);
                pc = 0x525479;
                continue;
            }
            0x525455 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x223;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525479; continue; }
                pc = 0x52546A;
                continue;
            }
            0x52546A => {
                fl_a = ecx; fl_b = 0x1FB;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(edx.wrapping_add(0x7E2D), ((ecx & 0xFF)) as u8);
                pc = 0x525479;
                continue;
            }
            0x525479 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD963)) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(0x7E40), ((ecx & 0xFF)) as u8);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                edx = (self.m.r8(ecx.wrapping_add(0x6AC430)) as u32);
                fl_a = edx; fl_b = 7;
                edx = edx.wrapping_sub(7);
                fl_a = edx; fl_b = 4;
                if fl_a > fl_b { pc = 0x525583; continue; }
                pc = 0x5254B0;
                continue;
            }
            0x5254B0 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ebx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ebx.wrapping_add(0xD778)); fl_b = 0x157;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5254CC; continue; }
                pc = 0x5254C5;
                continue;
            }
            0x5254C5 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x525577;
                continue;
            }
            0x5254CC => {
                edx = (edx & !0xFF) | (((self.m.r8(ebx) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5254F9; continue; }
                pc = 0x5254D2;
                continue;
            }
            0x5254D2 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x525555; continue; }
                pc = 0x5254DE;
                continue;
            }
            0x5254DE => {
                ecx = self.m.r32(ebx.wrapping_add(0xDB18));
                fl_a = ecx; fl_b = 0x13A;
                ecx = ecx.wrapping_sub(0x13A);
                fl_a = ecx; fl_b = 0xF6;
                if fl_a >= fl_b { pc = 0x525555; continue; }
                pc = 0x5254F2;
                continue;
            }
            0x5254F2 => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                pc = 0x525577;
                continue;
            }
            0x5254F9 => {
                eax = self.m.r32(ebx.wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x230;
                ecx = ebx.wrapping_add(0x4C);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52553A; continue; }
                pc = 0x525506;
                continue;
            }
            0x525506 => {
                eax = (edx & 0xFF);
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x525533; continue; }
                pc = 0x525511;
                continue;
            }
            0x525511 => {
                edx = eax;
                pc = 0x525513;
                continue;
            }
            0x525513 => {
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = 0x230;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52552B; continue; }
                pc = 0x52551C;
                continue;
            }
            0x52551C => {
                fl_a = eax; fl_b = 0x13A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525528; continue; }
                pc = 0x525523;
                continue;
            }
            0x525523 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x52552B;
                continue;
            }
            0x525528 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x52552B;
                continue;
            }
            0x52552B => {
                let addo = 0x50;
                ecx = ecx.wrapping_add(0x50);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x525513; continue; }
                pc = 0x525533;
                continue;
            }
            0x525533 => {
                fl_a = edi; fl_b = esi;
                eax = (eax & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                pc = 0x525542;
                continue;
            }
            0x52553A => {
                fl_a = eax; fl_b = 0x13A;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                pc = 0x525542;
                continue;
            }
            0x525542 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525577; continue; }
                pc = 0x52554B;
                continue;
            }
            0x52554B => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ebx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x525559; continue; }
                pc = 0x525555;
                continue;
            }
            0x525555 => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x525577;
                continue;
            }
            0x525559 => {
                ecx = (((ecx & 0xFF) as u8 as i8 as i32) as u32);
                edx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x230;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525577; continue; }
                pc = 0x52556E;
                continue;
            }
            0x52556E => {
                fl_a = ecx; fl_b = 0x13A;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                pc = 0x525577;
                continue;
            }
            0x525577 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                { let v = ((self.m.r8(ecx.wrapping_add(0x7E40)) as u32).wrapping_sub((eax & 0xFF))) as u8; self.m.w8(ecx.wrapping_add(0x7E40), v); }
                pc = 0x525583;
                continue;
            }
            0x525583 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x7E30;
                eax = eax.wrapping_add(0x7E30);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w8(eax.wrapping_add(0xC), ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x16C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5256C5; continue; }
                pc = 0x5255B4;
                continue;
            }
            0x5255B4 => {
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5255ED; continue; }
                pc = 0x5255B9;
                continue;
            }
            0x5255B9 => {
                edx = ebp;
                fl_a = (((self.m.r8(edx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5255E0; continue; }
                pc = 0x5255C4;
                continue;
            }
            0x5255C4 => {
                fl_a = self.m.r32(eax.wrapping_add(0xDB18)); fl_b = 0x247;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5255E0; continue; }
                pc = 0x5255D0;
                continue;
            }
            0x5255D0 => {
                eax = 1;
                self.m.w8(ecx.wrapping_add(0x7E30), ((eax & 0xFF)) as u8);
                pc = 0x5256C5;
                continue;
            }
            0x5255E0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ecx.wrapping_add(0x7E30), ((eax & 0xFF)) as u8);
                pc = 0x5256C5;
                continue;
            }
            0x5255ED => {
                fl_a = self.m.r32(eax.wrapping_add(0x4C)); fl_b = 0x247;
                eax = ebp;
                edx = self.m.r32(eax.wrapping_add(0x488));
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                self.m.w8(edx.wrapping_add(0x7E30), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(eax.wrapping_add(0x488));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E30)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ebx = ebp;
                if fl_a != fl_b { pc = 0x52566E; continue; }
                pc = 0x525616;
                continue;
            }
            0x525616 => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = 1;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52566E; continue; }
                pc = 0x52562A;
                continue;
            }
            0x52562A => {
                esi = 0x50;
                pc = 0x525630;
                continue;
            }
            0x525630 => {
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4C)); fl_b = 0x247;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525648; continue; }
                pc = 0x52563A;
                continue;
            }
            0x52563A => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x525660; continue; }
                pc = 0x52563E;
                continue;
            }
            0x52563E => {
                edi = ecx;
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7E30), (1) as u8);
                pc = 0x525648;
                continue;
            }
            0x525648 => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ebp = (self.m.r8(eax) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x50;
                esi = esi.wrapping_add(0x50);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525630; continue; }
                pc = 0x52565E;
                continue;
            }
            0x52565E => {
                pc = 0x52566E;
                continue;
            }
            0x525660 => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w8(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7E30), (0) as u8);
                pc = 0x52566E;
                continue;
            }
            0x52566E => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5256C5; continue; }
                pc = 0x525677;
                continue;
            }
            0x525677 => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x5256C5; continue; }
                pc = 0x52568A;
                continue;
            }
            0x52568A => {
                edx = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                esi = edx.wrapping_add(edx.wrapping_mul(4));
                fl_c = ((esi as u64) >> (32 - 4)) as u32 & 1;
                esi = esi.wrapping_shl(4 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4C)); fl_b = 0x247;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5256C5; continue; }
                pc = 0x52569D;
                continue;
            }
            0x52569D => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x7E30), (ecx));
                self.m.w32(eax.wrapping_add(0x7E34), (ecx));
                self.m.w32(eax.wrapping_add(0x7E38), (ecx));
                self.m.w8(eax.wrapping_add(0x7E3C), ((ecx & 0xFF)) as u8);
                eax = self.m.r32(ebx.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7E30), (1) as u8);
                pc = 0x5256C5;
                continue;
            }
            0x5256C5 => {
                ecx = self.m.r32(esp.wrapping_add(0x54));
                ebp = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x84;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5256EC; continue; }
                pc = 0x5256E0;
                continue;
            }
            0x5256E0 => {
                self.m.w8(ebp.wrapping_add(0x7E3D), (0) as u8);
                pc = 0x5257F6;
                continue;
            }
            0x5256EC => {
                fl_a = ecx; fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5256FD; continue; }
                pc = 0x5256F1;
                continue;
            }
            0x5256F1 => {
                self.m.w8(ebp.wrapping_add(0x7E3D), (1) as u8);
                pc = 0x5257F6;
                continue;
            }
            0x5256FD => {
                ebx = (ebx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x525738; continue; }
                pc = 0x525703;
                continue;
            }
            0x525703 => {
                edx = self.m.r32(esp.wrapping_add(0x54));
                fl_a = (((self.m.r8(edx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52572B; continue; }
                pc = 0x52570F;
                continue;
            }
            0x52570F => {
                fl_a = self.m.r32(eax.wrapping_add(0xDB18)); fl_b = 0x3EB;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52572B; continue; }
                pc = 0x52571B;
                continue;
            }
            0x52571B => {
                eax = 1;
                self.m.w8(ebp.wrapping_add(0x7E3D), ((eax & 0xFF)) as u8);
                pc = 0x5257F6;
                continue;
            }
            0x52572B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ebp.wrapping_add(0x7E3D), ((eax & 0xFF)) as u8);
                pc = 0x5257F6;
                continue;
            }
            0x525738 => {
                ecx = self.m.r32(eax.wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x3EB;
                edx = eax.wrapping_add(0x4C);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52578A; continue; }
                pc = 0x525746;
                continue;
            }
            0x525746 => {
                ecx = (ebx & 0xFF);
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x525783; continue; }
                pc = 0x525751;
                continue;
            }
            0x525751 => {
                eax = edx;
                edx = ecx;
                ebx = edi.wrapping_sub(2);
                pc = 0x525760;
                continue;
            }
            0x525760 => {
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = 0x3EB;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52577B; continue; }
                pc = 0x52576A;
                continue;
            }
            0x52576A => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x525778; continue; }
                pc = 0x52576E;
                continue;
            }
            0x52576E => {
                fl_a = self.m.r32(eax.wrapping_sub(4)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525778; continue; }
                pc = 0x525773;
                continue;
            }
            0x525773 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x52577B;
                continue;
            }
            0x525778 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x52577B;
                continue;
            }
            0x52577B => {
                let addo = 0x50;
                eax = eax.wrapping_add(0x50);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x525760; continue; }
                pc = 0x525783;
                continue;
            }
            0x525783 => {
                fl_a = esi; fl_b = edi;
                eax = (eax & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                pc = 0x52579D;
                continue;
            }
            0x52578A => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x525798; continue; }
                pc = 0x52578E;
                continue;
            }
            0x52578E => {
                fl_a = self.m.r32(eax.wrapping_add(0x48)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525798; continue; }
                pc = 0x525794;
                continue;
            }
            0x525794 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52579D;
                continue;
            }
            0x525798 => {
                eax = 1;
                pc = 0x52579D;
                continue;
            }
            0x52579D => {
                ecx = self.m.r32(esp.wrapping_add(0x54));
                self.m.w8(ebp.wrapping_add(0x7E3D), ((eax & 0xFF)) as u8);
                fl_a = (((self.m.r8(ecx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5257F6; continue; }
                pc = 0x5257B0;
                continue;
            }
            0x5257B0 => {
                edx = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x5257F6; continue; }
                pc = 0x5257C3;
                continue;
            }
            0x5257C3 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = edx;
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x3EB;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5257F6; continue; }
                pc = 0x5257DD;
                continue;
            }
            0x5257DD => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5257EB; continue; }
                pc = 0x5257E1;
                continue;
            }
            0x5257E1 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x48)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5257EB; continue; }
                pc = 0x5257E7;
                continue;
            }
            0x5257E7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5257F0;
                continue;
            }
            0x5257EB => {
                eax = 1;
                pc = 0x5257F0;
                continue;
            }
            0x5257F0 => {
                self.m.w8(edx.wrapping_add(0x7E3D), ((eax & 0xFF)) as u8);
                pc = 0x5257F6;
                continue;
            }
            0x5257F6 => {
                edx = self.m.r32(esp.wrapping_add(0x54));
                esi = self.m.r32(edx.wrapping_add(0x488));
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x84;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525824; continue; }
                pc = 0x525813;
                continue;
            }
            0x525813 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(esi.wrapping_add(0x7E3E), (0) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525824 => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52590F; continue; }
                pc = 0x52582E;
                continue;
            }
            0x52582E => {
                ecx = self.m.r32(eax.wrapping_add(0xDB18));
                fl_a = ecx; fl_b = 0x3C2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52584E; continue; }
                pc = 0x52583C;
                continue;
            }
            0x52583C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(esi.wrapping_add(0x7E3E), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52584E => {
                fl_a = ecx; fl_b = 0x386;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52583C; continue; }
                pc = 0x525856;
                continue;
            }
            0x525856 => {
                fl_a = ecx; fl_b = 0xFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525873; continue; }
                pc = 0x52585E;
                continue;
            }
            0x52585E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 8;
                self.m.w8(esi.wrapping_add(0x7E3E), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525873 => {
                fl_a = ecx; fl_b = 0x68;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52588D; continue; }
                pc = 0x525878;
                continue;
            }
            0x525878 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 7;
                self.m.w8(esi.wrapping_add(0x7E3E), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52588D => {
                fl_a = ecx; fl_b = 0x62;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5258A7; continue; }
                pc = 0x525892;
                continue;
            }
            0x525892 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 6;
                self.m.w8(esi.wrapping_add(0x7E3E), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5258A7 => {
                fl_a = ecx; fl_b = 0x5F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5258C1; continue; }
                pc = 0x5258AC;
                continue;
            }
            0x5258AC => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 5;
                self.m.w8(esi.wrapping_add(0x7E3E), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5258C1 => {
                fl_a = ecx; fl_b = 0x1C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5258DB; continue; }
                pc = 0x5258C6;
                continue;
            }
            0x5258C6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 4;
                self.m.w8(esi.wrapping_add(0x7E3E), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5258DB => {
                fl_a = ecx; fl_b = 0x1A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5258F5; continue; }
                pc = 0x5258E0;
                continue;
            }
            0x5258E0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 3;
                self.m.w8(esi.wrapping_add(0x7E3E), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5258F5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w8(esi.wrapping_add(0x7E3E), ((eax & 0xFF)) as u8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52590F => {
                esi = eax.wrapping_add(0x4C);
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 0x386;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525A35; continue; }
                pc = 0x52591F;
                continue;
            }
            0x52591F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                self.m.w32(esp.wrapping_add(0x44), (eax));
                self.m.w32(esp.wrapping_add(0x48), (eax));
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                self.m.w8(esp.wrapping_add(0x13), ((eax & 0xFF)) as u8);
                eax = (edx & 0xFF);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                if (fl_a as i32) <= 0 { pc = 0x525A01; continue; }
                pc = 0x52595C;
                continue;
            }
            0x52595C => {
                edi = eax;
                edx = ecx.wrapping_add(1);
                pc = 0x525961;
                continue;
            }
            0x525961 => {
                ecx = self.m.r32(esi);
                fl_a = ecx; fl_b = 0x3C2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525970; continue; }
                pc = 0x52596B;
                continue;
            }
            0x52596B => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5259D1;
                continue;
            }
            0x525970 => {
                fl_a = ecx; fl_b = 0x386;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52597C; continue; }
                pc = 0x525978;
                continue;
            }
            0x525978 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5259D1;
                continue;
            }
            0x52597C => {
                fl_a = ecx; fl_b = 0xFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52598B; continue; }
                pc = 0x525984;
                continue;
            }
            0x525984 => {
                eax = 8;
                pc = 0x5259D1;
                continue;
            }
            0x52598B => {
                fl_a = ecx; fl_b = 0x68;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525997; continue; }
                pc = 0x525990;
                continue;
            }
            0x525990 => {
                eax = 7;
                pc = 0x5259D1;
                continue;
            }
            0x525997 => {
                fl_a = ecx; fl_b = 0x62;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5259A3; continue; }
                pc = 0x52599C;
                continue;
            }
            0x52599C => {
                eax = 6;
                pc = 0x5259D1;
                continue;
            }
            0x5259A3 => {
                fl_a = ecx; fl_b = 0x5F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5259AF; continue; }
                pc = 0x5259A8;
                continue;
            }
            0x5259A8 => {
                eax = 5;
                pc = 0x5259D1;
                continue;
            }
            0x5259AF => {
                fl_a = ecx; fl_b = 0x1C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5259BB; continue; }
                pc = 0x5259B4;
                continue;
            }
            0x5259B4 => {
                eax = 4;
                pc = 0x5259D1;
                continue;
            }
            0x5259BB => {
                fl_a = ecx; fl_b = 0x1A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5259C7; continue; }
                pc = 0x5259C0;
                continue;
            }
            0x5259C0 => {
                eax = 3;
                pc = 0x5259D1;
                continue;
            }
            0x5259C7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x5259D1;
                continue;
            }
            0x5259D1 => {
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2C)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2C)); fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2C));
                if (fl_a as i32) <= 0 { pc = 0x5259F2; continue; }
                pc = 0x5259DD;
                continue;
            }
            0x5259DD => {
                fl_a = ebp; fl_b = ecx;
                if fl_a < fl_b { pc = 0x5259EC; continue; }
                pc = 0x5259E1;
                continue;
            }
            0x5259E1 => {
                if fl_a != fl_b { pc = 0x5259F2; continue; }
                pc = 0x5259E3;
                continue;
            }
            0x5259E3 => {
                ebx = (((self.m.r8(esp.wrapping_add(0x13)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5259F2; continue; }
                pc = 0x5259EC;
                continue;
            }
            0x5259EC => {
                ebp = ecx;
                self.m.w8(esp.wrapping_add(0x13), ((eax & 0xFF)) as u8);
                pc = 0x5259F2;
                continue;
            }
            0x5259F2 => {
                let addo = 0x50;
                esi = esi.wrapping_add(0x50);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                if fl_a != fl_b { pc = 0x525961; continue; }
                pc = 0x5259FD;
                continue;
            }
            0x5259FD => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x525A01;
                continue;
            }
            0x525A01 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                edx = ecx.wrapping_add(eax.wrapping_mul(1));
                fl_a = edx; fl_b = ebp;
                ebx = (ebx & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x525A25; continue; }
                pc = 0x525A11;
                continue;
            }
            0x525A11 => {
                fl_a = ecx; fl_b = ebp;
                if fl_a < fl_b { pc = 0x525A25; continue; }
                pc = 0x525A15;
                continue;
            }
            0x525A15 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w8(eax.wrapping_add(0x7E3E), (0) as u8);
                pc = 0x525AA0;
                continue;
            }
            0x525A25 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF);
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                pc = 0x525AA0;
                continue;
            }
            0x525A35 => {
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x3C2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525A42; continue; }
                pc = 0x525A3E;
                continue;
            }
            0x525A3E => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x525A96;
                continue;
            }
            0x525A42 => {
                fl_a = eax; fl_b = 0xFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525A50; continue; }
                pc = 0x525A49;
                continue;
            }
            0x525A49 => {
                ecx = 8;
                pc = 0x525A96;
                continue;
            }
            0x525A50 => {
                fl_a = eax; fl_b = 0x68;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525A5C; continue; }
                pc = 0x525A55;
                continue;
            }
            0x525A55 => {
                ecx = 7;
                pc = 0x525A96;
                continue;
            }
            0x525A5C => {
                fl_a = eax; fl_b = 0x62;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525A68; continue; }
                pc = 0x525A61;
                continue;
            }
            0x525A61 => {
                ecx = 6;
                pc = 0x525A96;
                continue;
            }
            0x525A68 => {
                fl_a = eax; fl_b = 0x5F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525A74; continue; }
                pc = 0x525A6D;
                continue;
            }
            0x525A6D => {
                ecx = 5;
                pc = 0x525A96;
                continue;
            }
            0x525A74 => {
                fl_a = eax; fl_b = 0x1C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525A80; continue; }
                pc = 0x525A79;
                continue;
            }
            0x525A79 => {
                ecx = 4;
                pc = 0x525A96;
                continue;
            }
            0x525A80 => {
                fl_a = eax; fl_b = 0x1A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525A8C; continue; }
                pc = 0x525A85;
                continue;
            }
            0x525A85 => {
                ecx = 3;
                pc = 0x525A96;
                continue;
            }
            0x525A8C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = 0x525A96;
                continue;
            }
            0x525A96 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w8(eax.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                pc = 0x525AA0;
                continue;
            }
            0x525AA0 => {
                eax = self.m.r32(esp.wrapping_add(0x54));
                fl_a = (((self.m.r8(eax.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525BD0; continue; }
                pc = 0x525AB1;
                continue;
            }
            0x525AB1 => {
                edx = self.m.r32(eax.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x525AD5; continue; }
                pc = 0x525AC4;
                continue;
            }
            0x525AC4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3E), (1) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525AD5 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x386;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525BBE; continue; }
                pc = 0x525AED;
                continue;
            }
            0x525AED => {
                fl_a = eax; fl_b = 0x3C2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525B06; continue; }
                pc = 0x525AF4;
                continue;
            }
            0x525AF4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525B06 => {
                fl_a = eax; fl_b = 0xFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525B22; continue; }
                pc = 0x525B0D;
                continue;
            }
            0x525B0D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 8;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525B22 => {
                fl_a = eax; fl_b = 0x68;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525B3C; continue; }
                pc = 0x525B27;
                continue;
            }
            0x525B27 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 7;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525B3C => {
                fl_a = eax; fl_b = 0x62;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525B56; continue; }
                pc = 0x525B41;
                continue;
            }
            0x525B41 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 6;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525B56 => {
                fl_a = eax; fl_b = 0x5F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525B70; continue; }
                pc = 0x525B5B;
                continue;
            }
            0x525B5B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 5;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525B70 => {
                fl_a = eax; fl_b = 0x1C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525B8A; continue; }
                pc = 0x525B75;
                continue;
            }
            0x525B75 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 4;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525B8A => {
                fl_a = eax; fl_b = 0x1A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525BA4; continue; }
                pc = 0x525B8F;
                continue;
            }
            0x525B8F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = 3;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525BA4 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w8(edx.wrapping_add(0x7E3E), ((ecx & 0xFF)) as u8);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525BBE => {
                fl_a = eax; fl_b = 0x3C2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525BD0; continue; }
                pc = 0x525BC5;
                continue;
            }
            0x525BC5 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x525BD0; continue; }
                pc = 0x525BC9;
                continue;
            }
            0x525BC9 => {
                self.m.w8(edx.wrapping_add(0x7E3E), (0) as u8);
                pc = 0x525BD0;
                continue;
            }
            0x525BD0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x525be0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_525be0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x525BE0, 0);
        let mut pc = 0x525BE0u32;
        loop {
            match pc {
            0x525BE0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                ebp = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x157;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525C0B; continue; }
                pc = 0x525BFF;
                continue;
            }
            0x525BFF => {
                self.m.w8(ebp.wrapping_add(0x7E2E), (0) as u8);
                pc = 0x525D4D;
                continue;
            }
            0x525C0B => {
                edx = (edx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x525C5B; continue; }
                pc = 0x525C11;
                continue;
            }
            0x525C11 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x525C4E; continue; }
                pc = 0x525C19;
                continue;
            }
            0x525C19 => {
                fl_a = self.m.r32(eax.wrapping_add(0xDB18)); fl_b = 0x230;
                if fl_a < fl_b { pc = 0x525C3E; continue; }
                pc = 0x525C25;
                continue;
            }
            0x525C25 => {
                eax = self.m.r32(eax.wrapping_add(0xDB14));
                fl_a = eax; fl_b = 0xA;
                if fl_a != fl_b { pc = 0x525C37; continue; }
                pc = 0x525C30;
                continue;
            }
            0x525C30 => {
                fl_a = ecx; fl_b = 0x21;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525C3E; continue; }
                pc = 0x525C35;
                continue;
            }
            0x525C35 => {
                fl_a = eax; fl_b = eax;
                pc = 0x525C37;
                continue;
            }
            0x525C37 => {
                if fl_a <= fl_b { pc = 0x525C4E; continue; }
                pc = 0x525C39;
                continue;
            }
            0x525C39 => {
                fl_a = eax; fl_b = 0x10;
                if fl_a >= fl_b { pc = 0x525C4E; continue; }
                pc = 0x525C3E;
                continue;
            }
            0x525C3E => {
                eax = 1;
                self.m.w8(ebp.wrapping_add(0x7E2E), ((eax & 0xFF)) as u8);
                pc = 0x525D4D;
                continue;
            }
            0x525C4E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ebp.wrapping_add(0x7E2E), ((eax & 0xFF)) as u8);
                pc = 0x525D4D;
                continue;
            }
            0x525C5B => {
                ecx = self.m.r32(eax.wrapping_add(0x4C));
                fl_a = ecx; fl_b = 0x230;
                esi = eax.wrapping_add(0x4C);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525CAF; continue; }
                pc = 0x525C69;
                continue;
            }
            0x525C69 => {
                ecx = (edx & 0xFF);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x525CA4; continue; }
                pc = 0x525C74;
                continue;
            }
            0x525C74 => {
                eax = esi;
                edx = ecx;
                pc = 0x525C80;
                continue;
            }
            0x525C80 => {
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = 0x230;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525C9C; continue; }
                pc = 0x525C8A;
                continue;
            }
            0x525C8A => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x525C99; continue; }
                pc = 0x525C8E;
                continue;
            }
            0x525C8E => {
                fl_a = self.m.r32(eax.wrapping_sub(4)); fl_b = 0x21;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525C99; continue; }
                pc = 0x525C94;
                continue;
            }
            0x525C94 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x525C9C;
                continue;
            }
            0x525C99 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x525C9C;
                continue;
            }
            0x525C9C => {
                let addo = 0x50;
                eax = eax.wrapping_add(0x50);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x525C80; continue; }
                pc = 0x525CA4;
                continue;
            }
            0x525CA4 => {
                fl_a = edi; fl_b = ebx;
                edi = self.m.r32(esp.wrapping_add(0x14));
                eax = (eax & !0xFF) | (((fl_a > fl_b) as u32) & 0xFF);
                pc = 0x525CC2;
                continue;
            }
            0x525CAF => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x525CBD; continue; }
                pc = 0x525CB3;
                continue;
            }
            0x525CB3 => {
                fl_a = self.m.r32(eax.wrapping_add(0x48)); fl_b = 0x21;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525CBD; continue; }
                pc = 0x525CB9;
                continue;
            }
            0x525CB9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x525CC2;
                continue;
            }
            0x525CBD => {
                eax = 1;
                pc = 0x525CC2;
                continue;
            }
            0x525CC2 => {
                self.m.w8(ebp.wrapping_add(0x7E2E), ((eax & 0xFF)) as u8);
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525D9F; continue; }
                pc = 0x525CD5;
                continue;
            }
            0x525CD5 => {
                esi = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x525CF1; continue; }
                pc = 0x525CE8;
                continue;
            }
            0x525CE8 => {
                self.m.w8(esi.wrapping_add(0x7E2E), (0) as u8);
                pc = 0x525D4D;
                continue;
            }
            0x525CF1 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = esi;
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x230;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525D4D; continue; }
                pc = 0x525D0B;
                continue;
            }
            0x525D0B => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x525D42; continue; }
                pc = 0x525D0F;
                continue;
            }
            0x525D0F => {
                ebx = 0x21;
                fl_a = self.m.r32(ecx.wrapping_add(0x48)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525D42; continue; }
                pc = 0x525D19;
                continue;
            }
            0x525D19 => {
                eax = self.m.r32(edx.wrapping_add(0xDB14));
                fl_a = eax; fl_b = 0xA;
                if fl_a != fl_b { pc = 0x525D2E; continue; }
                pc = 0x525D24;
                continue;
            }
            0x525D24 => {
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525D42; continue; }
                pc = 0x525D2C;
                continue;
            }
            0x525D2C => {
                fl_a = eax; fl_b = eax;
                pc = 0x525D2E;
                continue;
            }
            0x525D2E => {
                if fl_a <= fl_b { pc = 0x525D3E; continue; }
                pc = 0x525D30;
                continue;
            }
            0x525D30 => {
                fl_a = eax; fl_b = 0x10;
                if fl_a >= fl_b { pc = 0x525D3E; continue; }
                pc = 0x525D35;
                continue;
            }
            0x525D35 => {
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525D42; continue; }
                pc = 0x525D3E;
                continue;
            }
            0x525D3E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x525D47;
                continue;
            }
            0x525D42 => {
                eax = 1;
                pc = 0x525D47;
                continue;
            }
            0x525D47 => {
                self.m.w8(esi.wrapping_add(0x7E2E), ((eax & 0xFF)) as u8);
                pc = 0x525D4D;
                continue;
            }
            0x525D4D => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525D9F; continue; }
                pc = 0x525D56;
                continue;
            }
            0x525D56 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                fl_a = (((self.m.r8(eax.wrapping_add(0x7E2E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525D9F; continue; }
                pc = 0x525D65;
                continue;
            }
            0x525D65 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) >= 0 { pc = 0x525D7B; continue; }
                pc = 0x525D72;
                continue;
            }
            0x525D72 => {
                self.m.w8(eax.wrapping_add(0x7E2F), (0) as u8);
                pc = 0x525DAC;
                continue;
            }
            0x525D7B => {
                ecx = (((ecx & 0xFF) as u8 as i8 as i32) as u32);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4C));
                fl_a = edx; fl_b = 0x230;
                edx = edx.wrapping_sub(0x230);
                fl_a = edx; fl_b = 0x23B;
                ecx = (ecx & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                self.m.w8(eax.wrapping_add(0x7E2F), ((ecx & 0xFF)) as u8);
                pc = 0x525DAC;
                continue;
            }
            0x525D9F => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(0x7E2F), (0) as u8);
                pc = 0x525DAC;
                continue;
            }
            0x525DAC => {
                ebp = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                esi = 0xFFFFFFFE;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525DD0; continue; }
                pc = 0x525DC2;
                continue;
            }
            0x525DC2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ebp.wrapping_add(0x7E3F), (0) as u8);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525DD0 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x525E0B; continue; }
                pc = 0x525DD6;
                continue;
            }
            0x525DD6 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x525DF9; continue; }
                pc = 0x525DDE;
                continue;
            }
            0x525DDE => {
                fl_a = self.m.r32(ecx.wrapping_add(0xDB18)); fl_b = 0x3EB;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525DF9; continue; }
                pc = 0x525DEA;
                continue;
            }
            0x525DEA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ebp.wrapping_add(0x7E3F), ((eax & 0xFF)) as u8);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525DF9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(ebp.wrapping_add(0x7E3F), ((eax & 0xFF)) as u8);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525E0B => {
                edx = self.m.r32(ecx.wrapping_add(0x4C));
                fl_a = edx; fl_b = 0x3EB;
                eax = ecx.wrapping_add(0x4C);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525E5A; continue; }
                pc = 0x525E19;
                continue;
            }
            0x525E19 => {
                ecx = (ebx & 0xFF);
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x525E4A; continue; }
                pc = 0x525E24;
                continue;
            }
            0x525E24 => {
                edx = ecx;
                pc = 0x525E26;
                continue;
            }
            0x525E26 => {
                ecx = self.m.r32(eax);
                fl_a = ecx; fl_b = 0x3EB;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525E42; continue; }
                pc = 0x525E30;
                continue;
            }
            0x525E30 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x525E3F; continue; }
                pc = 0x525E34;
                continue;
            }
            0x525E34 => {
                fl_a = self.m.r32(eax.wrapping_sub(4)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525E3F; continue; }
                pc = 0x525E3A;
                continue;
            }
            0x525E3A => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x525E42;
                continue;
            }
            0x525E3F => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x525E42;
                continue;
            }
            0x525E42 => {
                let addo = 0x50;
                eax = eax.wrapping_add(0x50);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x525E26; continue; }
                pc = 0x525E4A;
                continue;
            }
            0x525E4A => {
                fl_a = esi; fl_b = edi;
                edi = self.m.r32(esp.wrapping_add(0x14));
                eax = (eax & !0xFF) | (((fl_a <= fl_b) as u32) & 0xFF);
                esi = 0xFFFFFFFE;
                pc = 0x525E6C;
                continue;
            }
            0x525E5A => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x525E6A; continue; }
                pc = 0x525E5E;
                continue;
            }
            0x525E5E => {
                fl_a = self.m.r32(ecx.wrapping_add(0x48)); fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525E6A; continue; }
                pc = 0x525E63;
                continue;
            }
            0x525E63 => {
                eax = 1;
                pc = 0x525E6C;
                continue;
            }
            0x525E6A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x525E6C;
                continue;
            }
            0x525E6C => {
                self.m.w8(ebp.wrapping_add(0x7E3F), ((eax & 0xFF)) as u8);
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x525ECB; continue; }
                pc = 0x525E7B;
                continue;
            }
            0x525E7B => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD9DD)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x525ECB; continue; }
                pc = 0x525E8E;
                continue;
            }
            0x525E8E => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = edx;
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(0x4C));
                fl_a = eax; fl_b = 0x3EB;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525ECB; continue; }
                pc = 0x525EA8;
                continue;
            }
            0x525EA8 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x525EC3; continue; }
                pc = 0x525EAC;
                continue;
            }
            0x525EAC => {
                fl_a = self.m.r32(ecx.wrapping_add(0x48)); fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x525EC3; continue; }
                pc = 0x525EB1;
                continue;
            }
            0x525EB1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w8(edx.wrapping_add(0x7E3F), ((eax & 0xFF)) as u8);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525EC3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(edx.wrapping_add(0x7E3F), ((eax & 0xFF)) as u8);
                pc = 0x525ECB;
                continue;
            }
            0x525ECB => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x525ee0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_525ee0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x525EE0, 0);
        let mut pc = 0x525EE0u32;
        loop {
            match pc {
            0x525EE0 => {
                ecx = self.m.r32(0x7A0EE0);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x525F0B; continue; }
                pc = 0x525EEA;
                continue;
            }
            0x525EEA => {
                eax = self.m.r32(ecx.wrapping_add(8));
                fl_a = self.m.r32(eax.wrapping_add(0x1A54)); fl_b = 0;
                if fl_a == fl_b { pc = 0x525F0B; continue; }
                pc = 0x525EF6;
                continue;
            }
            0x525EF6 => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                let addo = self.m.r32(eax.wrapping_add(0x1A54));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x1A54)));
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x525F08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5942b0(&mut r) { self.gen_bt.push(0x525F08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x525EE0, 0x525F08);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525F0B => {
                ecx = self.m.r32(0x7A0EDC);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x525F21; continue; }
                pc = 0x525F15;
                continue;
            }
            0x525F15 => {
                eax = self.m.r32(ecx.wrapping_add(8));
                fl_a = self.m.r32(eax.wrapping_add(0x1A54)); fl_b = 0;
                if fl_a != fl_b { pc = 0x525EF6; continue; }
                pc = 0x525F21;
                continue;
            }
            0x525F21 => {
                ecx = self.m.r32(0x69915C);
                eax = self.m.r32(esp.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x525F30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5942b0(&mut r) { self.gen_bt.push(0x525F30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x525EE0, 0x525F30);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x525f40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_525f40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x525F40, 0);
        let mut pc = 0x525F40u32;
        loop {
            match pc {
            0x525F40 => {
                eax = ecx;
                self.m.w32(eax, (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x525f50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_525f50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x525F50, 0);
        let mut pc = 0x525F50u32;
        loop {
            match pc {
            0x525F50 => {
                eax = (self.m.r16(ecx.wrapping_add(0x20)) as u32);
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                if fl_a != 0 { pc = 0x525F65; continue; }
                pc = 0x525F5E;
                continue;
            }
            0x525F5E => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x525F65 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (((self.m.r16(ecx.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                self.m.w16(ecx.wrapping_add(0x20), ((eax & 0xFFFF)) as u16);
                eax = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(ecx.wrapping_add(eax.wrapping_mul(2))) as u32) as u16 as i16 as i32) as u32);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x525F98; continue; }
                pc = 0x525F80;
                continue;
            }
            0x525F80 => {
                edx = ecx.wrapping_add(0x22);
                pc = 0x525F83;
                continue;
            }
            0x525F83 => {
                ebp = (((self.m.r16(edx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebp; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x525F98; continue; }
                pc = 0x525F8A;
                continue;
            }
            0x525F8A => {
                ebp = (((self.m.r16(ecx.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525F83; continue; }
                pc = 0x525F98;
                continue;
            }
            0x525F98 => {
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x525FB9; continue; }
                pc = 0x525F9C;
                continue;
            }
            0x525F9C => {
                edx = ecx.wrapping_add(edi.wrapping_mul(2)).wrapping_add(0x22);
                fl_a = edi; fl_b = esi;
                edi = edi.wrapping_sub(esi);
                pc = 0x525FA2;
                continue;
            }
            0x525FA2 => {
                ebp = (ebp & !0xFFFF) | (((self.m.r16(edx.wrapping_sub(2)) as u32)) & 0xFFFF);
                self.m.w16(edx, ((ebp & 0xFFFF)) as u16);
                ebp = (ebp & !0xFFFF) | (((self.m.r16(edx.wrapping_add(0x1E)) as u32)) & 0xFFFF);
                self.m.w16(edx.wrapping_add(0x20), ((ebp & 0xFFFF)) as u16);
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = 1;
                edi = edi.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x525FA2; continue; }
                pc = 0x525FB9;
                continue;
            }
            0x525FB9 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w16(ecx.wrapping_add(esi.wrapping_mul(2)).wrapping_add(0x22), ((ebx & 0xFFFF)) as u16);
                self.m.w16(ecx.wrapping_add(esi.wrapping_mul(2)).wrapping_add(0x42), ((eax & 0xFFFF)) as u16);
                let addo = ((1) & 0xFFFF);
                { let v = ((self.m.r16(ecx.wrapping_add(0x62)) as u32).wrapping_add(1)) as u16; self.m.w16(ecx.wrapping_add(0x62), v); }
                fl_a = (((self.m.r16(ecx.wrapping_add(0x62)) as u32)) & 0xFFFF); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x525fd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_525fd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x525FD0, 0);
        let mut pc = 0x525FD0u32;
        loop {
            match pc {
            0x525FD0 => {
                ecx = (((self.m.r16(edx.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= 0 { pc = 0x525FF1; continue; }
                pc = 0x525FDB;
                continue;
            }
            0x525FDB => {
                let addo = 0x42;
                edx = edx.wrapping_add(0x42);
                fl_a = edx; fl_b = addo;
                pc = 0x525FE0;
                continue;
            }
            0x525FE0 => {
                edi = (((self.m.r16(edx) as u32) as u16 as i16 as i32) as u32);
                fl_a = edi; fl_b = esi;
                if fl_a == fl_b { pc = 0x525FF4; continue; }
                pc = 0x525FE7;
                continue;
            }
            0x525FE7 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x525FE0; continue; }
                pc = 0x525FF1;
                continue;
            }
            0x525FF1 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x525FF4;
                continue;
            }
            0x525FF4 => {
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

    /// WA 0x526000 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_526000(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x526000, 0);
        let mut pc = 0x526000u32;
        loop {
            match pc {
            0x526000 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(eax.wrapping_add(0x62)) as u32)) & 0xFFFF); fl_b = (((edx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) <= (fl_b as u16 as i16) { pc = 0x526071; continue; }
                pc = 0x526008;
                continue;
            }
            0x526008 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi);
                ecx = eax.wrapping_add(0x42);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x526010;
                continue;
            }
            0x526010 => {
                ebx = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebx; fl_b = esi;
                if fl_a == fl_b { pc = 0x526028; continue; }
                pc = 0x526017;
                continue;
            }
            0x526017 => {
                ebx = (((self.m.r16(eax.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526010; continue; }
                pc = 0x526025;
                continue;
            }
            0x526025 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x526028 => {
                ecx = (((self.m.r16(eax.wrapping_add(0x20)) as u32) as u16 as i16 as i32) as u32);
                self.m.w16(eax.wrapping_add(ecx.wrapping_mul(2)), ((esi & 0xFFFF)) as u16);
                ecx = (((self.m.r16(eax.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                let addo = ((1) & 0xFFFF);
                { let v = ((self.m.r16(eax.wrapping_add(0x20)) as u32).wrapping_add(1)) as u16; self.m.w16(eax.wrapping_add(0x20), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x20)) as u32)) & 0xFFFF); fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x526064; continue; }
                pc = 0x526040;
                continue;
            }
            0x526040 => {
                ecx = eax.wrapping_add(edx.wrapping_mul(2)).wrapping_add(0x22);
                pc = 0x526044;
                continue;
            }
            0x526044 => {
                esi = (self.m.r16(ecx.wrapping_add(2)) as u32);
                self.m.w16(ecx, ((esi & 0xFFFF)) as u16);
                esi = (self.m.r16(ecx.wrapping_add(0x22)) as u32);
                self.m.w16(ecx.wrapping_add(0x20), ((esi & 0xFFFF)) as u16);
                esi = (((self.m.r16(eax.wrapping_add(0x62)) as u32) as u16 as i16 as i32) as u32);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526044; continue; }
                pc = 0x526064;
                continue;
            }
            0x526064 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi, (0xFFFFFFFF));
                let addo = ((0xFFFFFFFF) & 0xFFFF);
                { let v = ((self.m.r16(eax.wrapping_add(0x62)) as u32).wrapping_add(0xFFFFFFFF)) as u16; self.m.w16(eax.wrapping_add(0x62), v); }
                fl_a = (((self.m.r16(eax.wrapping_add(0x62)) as u32)) & 0xFFFF); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x526071;
                continue;
            }
            0x526071 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x526080 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_526080(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x526080, 0);
        let mut pc = 0x526080u32;
        loop {
            match pc {
            0x526080 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4AA060; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x525F40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0xD8);
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0xC4), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5260A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1fb6(&mut r) { self.gen_bt.push(0x5260A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526080, 0x5260A3);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0x10;
                pc = 0x5260B0;
                continue;
            }
            0x5260B0 => {
                self.m.w16(esi.wrapping_add(eax.wrapping_mul(2)).wrapping_add(0x378), ((eax & 0xFFFF)) as u16);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5260B0; continue; }
                pc = 0x5260BF;
                continue;
            }
            0x5260BF => {
                self.m.w16(esi.wrapping_add(0x398), ((ecx & 0xFFFF)) as u16);
                self.m.w16(esi.wrapping_add(0x3DA), ((edi & 0xFFFF)) as u16);
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5260D0;
                continue;
            }
            0x5260D0 => {
                self.m.w16(esi.wrapping_add(eax.wrapping_mul(2)).wrapping_add(0x3DC), ((eax & 0xFFFF)) as u16);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5260D0; continue; }
                pc = 0x5260DF;
                continue;
            }
            0x5260DF => {
                self.m.w16(esi.wrapping_add(0x3FC), ((ecx & 0xFFFF)) as u16);
                self.m.w16(esi.wrapping_add(0x43E), ((edi & 0xFFFF)) as u16);
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5260F0;
                continue;
            }
            0x5260F0 => {
                self.m.w16(esi.wrapping_add(eax.wrapping_mul(2)).wrapping_add(0x440), ((eax & 0xFFFF)) as u16);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5260F0; continue; }
                pc = 0x5260FF;
                continue;
            }
            0x5260FF => {
                self.m.w16(esi.wrapping_add(0x4A2), ((edi & 0xFFFF)) as u16);
                self.m.w16(esi.wrapping_add(0x460), ((ecx & 0xFFFF)) as u16);
                eax = esi;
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

    /// WA 0x526120 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_526120(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x526120, 0);
        let mut pc = 0x526120u32;
        loop {
            match pc {
            0x526120 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x379C), (ebx));
                self.m.w32(edi.wrapping_add(0x3930), (ebx));
                self.m.w32(edi.wrapping_add(0x3AC4), (ebx));
                self.m.w32(edi.wrapping_add(0x3C58), (ebx));
                self.m.w32(edi.wrapping_add(0x3DEC), (ebx));
                self.m.w32(edi.wrapping_add(0x3F80), (ebx));
                self.m.w32(edi.wrapping_add(0x4114), (ebx));
                self.m.w32(edi.wrapping_add(0x42A8), (ebx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x443C), (ebx));
                self.m.w32(edi.wrapping_add(0x45D0), (ebx));
                esi = edi.wrapping_add(0x72D8);
                self.m.w32(edi.wrapping_add(0x64D8), (ebx));
                self.m.w32(edi.wrapping_add(0x72A4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526177);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526080(&mut r) { self.gen_bt.push(0x526177); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526120, 0x526177);
                self.m.w32(edi.wrapping_add(0x8CBC), (ebx));
                self.m.w32(edi.wrapping_add(0x8CC0), (ebx));
                self.m.w32(edi.wrapping_add(0x8CCC), (ebx));
                self.m.w32(edi.wrapping_add(0x8CD0), (ebx));
                self.m.w32(edi.wrapping_add(0x8CDC), (ebx));
                self.m.w32(edi.wrapping_add(0x8CE0), (ebx));
                self.m.w32(edi.wrapping_add(0x8CEC), (ebx));
                self.m.w32(edi.wrapping_add(0x8CF0), (ebx));
                self.m.w32(edi.wrapping_add(0x9850), (ebx));
                self.m.w32(edi.wrapping_add(0x9854), (ebx));
                self.m.w32(edi.wrapping_add(0x9860), (ebx));
                self.m.w32(edi.wrapping_add(0x9864), (ebx));
                self.m.w32(edi.wrapping_add(0x9870), (ebx));
                self.m.w32(edi.wrapping_add(0x9874), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x9880), (ebx));
                self.m.w32(edi.wrapping_add(0x9884), (ebx));
                eax = edi;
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

    /// WA 0x5261e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5261e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5261E0, 0);
        let mut pc = 0x5261E0u32;
        loop {
            match pc {
            0x5261E0 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5261FD; continue; }
                pc = 0x5261EC;
                continue;
            }
            0x5261EC => {
                ecx = self.m.r32(ecx.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5261FD; continue; }
                pc = 0x5261FA;
                continue;
            }
            0x5261FA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5261FD => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x526210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_526210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x526210, 0);
        let mut pc = 0x526210u32;
        loop {
            match pc {
            0x526210 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0x6A7108;
                pc = 0x526220;
                continue;
            }
            0x526220 => {
                eax = self.m.r32(edi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526229);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x526229); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526210, 0x526229);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x526244; continue; }
                pc = 0x526230;
                continue;
            }
            0x526230 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526220; continue; }
                pc = 0x52623B;
                continue;
            }
            0x52623B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x526244 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x526270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_526270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x526270, 0);
        let mut pc = 0x526270u32;
        loop {
            match pc {
            0x526270 => {
                eax = self.m.r32(edx.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x526292; continue; }
                pc = 0x526282;
                continue;
            }
            0x526282 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = esi; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x526298; continue; }
                pc = 0x526292;
                continue;
            }
            0x526292 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x526298 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5262A3; continue; }
                pc = 0x52629E;
                continue;
            }
            0x52629E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5262A3 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5262C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5262C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526270, 0x5262C3);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5262d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5262d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5262D0, 0);
        let mut pc = 0x5262D0u32;
        loop {
            match pc {
            0x5262D0 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x350), (ecx));
                self.m.w32(eax.wrapping_add(0x354), (ecx));
                self.m.w32(eax.wrapping_add(0x358), (ecx));
                self.m.w32(eax.wrapping_add(0x35C), (ecx));
                self.m.w32(eax.wrapping_add(0x360), (ecx));
                self.m.w32(eax.wrapping_add(0x364), (ecx));
                self.m.w32(eax.wrapping_add(0x368), (ecx));
                self.m.w32(eax.wrapping_add(0x36C), (ecx));
                self.m.w32(eax.wrapping_add(0x370), (ecx));
                self.m.w32(eax.wrapping_add(0x374), (ecx));
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                self.m.w32(eax.wrapping_add(0x378), (ecx));
                self.m.w32(eax.wrapping_add(0x37C), (ecx));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x380), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x7A0880, (ebx));
                if fl_a == fl_b { pc = 0x52638E; continue; }
                pc = 0x52633C;
                continue;
            }
            0x52633C => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52638E; continue; }
                pc = 0x526346;
                continue;
            }
            0x526346 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526350;
                continue;
            }
            0x526350 => {
                edx = (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x450)) as u32) as u8 as i8 as i32) as u32);
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526371; continue; }
                pc = 0x52635C;
                continue;
            }
            0x52635C => {
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x451)) as u32)) & 0xFF);
                ebp = 1;
                ebp = ebp.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = ebp; fl_b = 0;
                { let v = (self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x350)) | ebp); self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x350), v); }
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x350)); fl_b = 0;
                pc = 0x526371;
                continue;
            }
            0x526371 => {
                edx = self.m.r32(eax.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0x44C)) as u32);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0xBB8;
                esi = esi.wrapping_add(0xBB8);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526350; continue; }
                pc = 0x52638E;
                continue;
            }
            0x52638E => {
                ecx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E70), (ebx));
                edx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7E74), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E78), (ebx));
                edx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7E7C), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E80), (ebx));
                edx = self.m.r32(eax.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7E84), (ebx));
                esi = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w16(esp.wrapping_add(0x20), ((ecx & 0xFFFF)) as u16);
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if fl_a <= fl_b { pc = 0x5264F2; continue; }
                pc = 0x5263FA;
                continue;
            }
            0x5263FA => {
                ecx = eax.wrapping_add(0x3AC);
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                ebx = 0x7E70;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x526410;
                continue;
            }
            0x526410 => {
                ecx = self.m.r32(eax.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x10));
                ebp = (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x450)) as u32) as u8 as i8 as i32) as u32);
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                ecx = (self.m.r8(ecx.wrapping_add(0x451)) as u32);
                if (fl_a as i32) >= 0 { pc = 0x526441; continue; }
                pc = 0x526432;
                continue;
            }
            0x526432 => {
                edx = (((self.m.r8(eax.wrapping_add(0x490)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(ebx.wrapping_add(esi.wrapping_mul(1)), (edx));
                pc = 0x5264C4;
                continue;
            }
            0x526441 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52647B; continue; }
                pc = 0x526446;
                continue;
            }
            0x526446 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52647B; continue; }
                pc = 0x52644F;
                continue;
            }
            0x52644F => {
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x83;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526464; continue; }
                pc = 0x52645B;
                continue;
            }
            0x52645B => {
                edi = 1;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                pc = 0x52646B;
                continue;
            }
            0x526464 => {
                edi = self.m.r32(eax.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x350));
                pc = 0x52646B;
                continue;
            }
            0x52646B => {
                edx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x350)) & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x526482; continue; }
                pc = 0x52647B;
                continue;
            }
            0x52647B => {
                self.m.w32(ebx.wrapping_add(esi.wrapping_mul(1)), (1));
                pc = 0x526482;
                continue;
            }
            0x526482 => {
                edx = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                esi = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ebp; fl_b = esi;
                if fl_a == fl_b { pc = 0x5264C4; continue; }
                pc = 0x526496;
                continue;
            }
            0x526496 => {
                fl_a = (((self.m.r8(esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = esp.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x1C);
                if fl_a != fl_b { pc = 0x5264C4; continue; }
                pc = 0x5264A1;
                continue;
            }
            0x5264A1 => {
                edi = 1;
                edi = edi.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edi; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x350)) & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5264C4; continue; }
                pc = 0x5264B1;
                continue;
            }
            0x5264B1 => {
                esi = ecx.wrapping_add(0x10);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ecx, (esi));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w8(edx, (1) as u8);
                pc = 0x5264C4;
                continue;
            }
            0x5264C4 => {
                esi = self.m.r32(eax.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                let addo = 0xBB8;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(0xBB8)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = ecx; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526410; continue; }
                pc = 0x5264F2;
                continue;
            }
            0x5264F2 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// GameWorld::InitGameState 0x526500 (stdcall runtime)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_526500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x526500, 0);
        let mut pc = 0x526500u32;
        loop {
            match pc {
            0x526500 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x613513; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xDB08)) as u32);
                self.m.w8(ebp.wrapping_add(0x490), ((edx & 0xFF)) as u8);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xDB09)) as u32);
                self.m.w8(ebp.wrapping_add(0x491), ((edx & 0xFF)) as u8);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x3C;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x600);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFFFFFD00;
                fl_a = edx; fl_b = 0;
                let addo = 0x400;
                edx = edx.wrapping_add(0x400);
                fl_a = edx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52656F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541620(&mut r) { self.gen_bt.push(0x52656F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52656F);
                { let v = 0x940; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526579);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526579); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526579);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x920; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52658C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52658C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52658C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                if fl_a == fl_b { pc = 0x5265A3; continue; }
                pc = 0x52659B;
                continue;
            }
            0x52659B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5265A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_524070(&mut r) { self.gen_bt.push(0x5265A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5265A1);
                pc = 0x5265A5;
                continue;
            }
            0x5265A3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5265A5;
                continue;
            }
            0x5265A5 => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x80D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x534), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5265C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5265C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5265C2);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x80B0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5265D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5265D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5265D3);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x510), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5265E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5265E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5265E9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x526604; continue; }
                pc = 0x5265F0;
                continue;
            }
            0x5265F0 => {
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0x1C), (ebx));
                self.m.w32(eax.wrapping_add(0x20), (ebx));
                self.m.w32(eax.wrapping_add(0x24), (ebx));
                pc = 0x526606;
                continue;
            }
            0x526604 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526606;
                continue;
            }
            0x526606 => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x12028; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x51C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526620);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526620); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526620);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x12008; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526631);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x526631); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526631);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x526646; continue; }
                pc = 0x526638;
                continue;
            }
            0x526638 => {
                self.m.w32(edi.wrapping_add(0x10004), (ebx));
                self.m.w32(edi, (0x10000));
                pc = 0x526648;
                continue;
            }
            0x526646 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526648;
                continue;
            }
            0x526648 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x264; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x524), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52665E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52665E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52665E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x244; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52666F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52666F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52666F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (3));
                if fl_a == fl_b { pc = 0x5266B8; continue; }
                pc = 0x526682;
                continue;
            }
            0x526682 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                esi = edi.wrapping_add(4);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x48), (eax));
                self.m.w32(edi, (0x664194));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52669B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb490(&mut r) { self.gen_bt.push(0x52669B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52669B);
                ecx = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(esi, (ebx));
                self.m.w32(edi.wrapping_add(0x240), (ecx));
                self.m.w32(edi.wrapping_add(0x22C), (ebx));
                self.m.w32(edi.wrapping_add(0x230), (ebx));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x5266BA;
                continue;
            }
            0x5266B8 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5266BA;
                continue;
            }
            0x5266BA => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x4A74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x528), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5266D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5266D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5266D4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x4A54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5266E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5266E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5266E5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5266FA; continue; }
                pc = 0x5266EC;
                continue;
            }
            0x5266EC => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edi.wrapping_add(0x4A50), (eax));
                pc = 0x5266FC;
                continue;
            }
            0x5266FA => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5266FC;
                continue;
            }
            0x5266FC => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x52C), (edi));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                edi = eax.wrapping_add(0x77BC);
                let addo = 0x77B8;
                eax = eax.wrapping_add(0x77B8);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526725);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x526725); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526725);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x77B0), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526738);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526738); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526738);
                self.m.w32(eax, (ebx));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x1C), (ebx));
                self.m.w32(eax.wrapping_add(0x20), (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (4));
                if fl_a == fl_b { pc = 0x5267C1; continue; }
                pc = 0x526768;
                continue;
            }
            0x526768 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD9B4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52678F; continue; }
                pc = 0x526779;
                continue;
            }
            0x526779 => {
                ecx = (((self.m.r8(ecx.wrapping_add(0xD9B1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                fl_a = ecx; fl_b = 0x21;
                if fl_a < fl_b { pc = 0x52678F; continue; }
                pc = 0x526788;
                continue;
            }
            0x526788 => {
                edi = 0x190;
                pc = 0x526791;
                continue;
            }
            0x52678F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526791;
                continue;
            }
            0x526791 => {
                ecx = self.m.r32(edx.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (self.m.r16(ecx.wrapping_add(0xD968)) as u32);
                ecx = self.m.r32(ecx.wrapping_add(0xD994));
                edx = edx.wrapping_mul(0x450);
                ecx = ecx.wrapping_mul(0x70);
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4F178);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x2DC;
                edi = edi.wrapping_add(0x2DC);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5267BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_545fd0(&mut r) { self.gen_bt.push(0x5267BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5267BF);
                pc = 0x5267C3;
                continue;
            }
            0x5267C1 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5267C3;
                continue;
            }
            0x5267C3 => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5267D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5267D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5267D1);
                edi = eax;
                self.m.w32(edi, (ebx));
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (5));
                if fl_a == fl_b { pc = 0x526835; continue; }
                pc = 0x5267FA;
                continue;
            }
            0x5267FA => {
                { let v = 0x2020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(4), (0x2000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52680B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52680B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52680B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52681C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52681C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52681C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (esi));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x526837;
                continue;
            }
            0x526835 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526837;
                continue;
            }
            0x526837 => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x3C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526845);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526845); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526845);
                edi = eax;
                self.m.w32(edi, (ebx));
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (6));
                if fl_a == fl_b { pc = 0x5268A9; continue; }
                pc = 0x52686E;
                continue;
            }
            0x52686E => {
                { let v = 0x2020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(4), (0x2000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52687F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52687F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52687F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526890);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x526890); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526890);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (esi));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x5268AB;
                continue;
            }
            0x5268A9 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5268AB;
                continue;
            }
            0x5268AB => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x28), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5268B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5268B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5268B9);
                edi = eax;
                self.m.w32(edi, (ebx));
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                self.m.w32(edi.wrapping_add(0x20), (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (7));
                if fl_a == fl_b { pc = 0x526926; continue; }
                pc = 0x5268EB;
                continue;
            }
            0x5268EB => {
                { let v = 0x10020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(4), (0x10000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5268FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5268FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5268FC);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52690D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52690D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52690D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (esi));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x526928;
                continue;
            }
            0x526926 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526928;
                continue;
            }
            0x526928 => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x40), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526936);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526936); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526936);
                edi = eax;
                self.m.w32(edi, (ebx));
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                self.m.w32(edi.wrapping_add(0x20), (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (8));
                if fl_a == fl_b { pc = 0x5269A3; continue; }
                pc = 0x526968;
                continue;
            }
            0x526968 => {
                { let v = 0x10020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(4), (0x10000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526979);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526979); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526979);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52698A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52698A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52698A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (esi));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x5269A5;
                continue;
            }
            0x5269A3 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5269A5;
                continue;
            }
            0x5269A5 => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_add(0x14), (edi));
                self.m.w32(ebp.wrapping_add(0x44), (ebx));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x526A06; continue; }
                pc = 0x5269BA;
                continue;
            }
            0x5269BA => {
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5269C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5269C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5269C1);
                esi = eax;
                self.m.w32(esi, (ebx));
                self.m.w32(esi.wrapping_add(4), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0xC), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (9));
                if fl_a == fl_b { pc = 0x5269F6; continue; }
                pc = 0x5269EA;
                continue;
            }
            0x5269EA => {
                eax = 0x1000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5269F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541060(&mut r) { self.gen_bt.push(0x5269F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5269F4);
                pc = 0x5269F8;
                continue;
            }
            0x5269F6 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5269F8;
                continue;
            }
            0x5269F8 => {
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                self.m.w32(ebp.wrapping_add(0x44), (eax));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x526A06;
                continue;
            }
            0x526A06 => {
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526A0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526A0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526A0D);
                self.m.w32(eax, (ebx));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x1C), (ebx));
                self.m.w32(eax.wrapping_add(0x20), (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0xA));
                if fl_a == fl_b { pc = 0x526A96; continue; }
                pc = 0x526A3D;
                continue;
            }
            0x526A3D => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD9B4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x526A64; continue; }
                pc = 0x526A4E;
                continue;
            }
            0x526A4E => {
                ecx = (((self.m.r8(ecx.wrapping_add(0xD9B1)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                fl_a = ecx; fl_b = 0x21;
                if fl_a < fl_b { pc = 0x526A64; continue; }
                pc = 0x526A5D;
                continue;
            }
            0x526A5D => {
                edi = 0x190;
                pc = 0x526A66;
                continue;
            }
            0x526A64 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526A66;
                continue;
            }
            0x526A66 => {
                ecx = self.m.r32(edx.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (self.m.r16(ecx.wrapping_add(0xD968)) as u32);
                ecx = self.m.r32(ecx.wrapping_add(0xD994));
                edx = edx.wrapping_mul(0x450);
                ecx = ecx.wrapping_mul(0x70);
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4F178);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x2DC;
                edi = edi.wrapping_add(0x2DC);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526A94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_545fd0(&mut r) { self.gen_bt.push(0x526A94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526A94);
                pc = 0x526A98;
                continue;
            }
            0x526A96 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526A98;
                continue;
            }
            0x526A98 => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                { let v = 0xB94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x48), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526AA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x526AA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526AA9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x526AE2; continue; }
                pc = 0x526AB0;
                continue;
            }
            0x526AB0 => {
                self.m.w32(eax.wrapping_add(0xB54), (ebx));
                self.m.w32(eax.wrapping_add(0xB58), (ebx));
                self.m.w32(eax.wrapping_add(0xB64), (ebx));
                self.m.w32(eax.wrapping_add(0xB68), (ebx));
                self.m.w32(eax.wrapping_add(0xB74), (ebx));
                self.m.w32(eax.wrapping_add(0xB78), (ebx));
                self.m.w32(eax.wrapping_add(0xB84), (ebx));
                self.m.w32(eax.wrapping_add(0xB88), (ebx));
                pc = 0x526AE4;
                continue;
            }
            0x526AE2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526AE4;
                continue;
            }
            0x526AE4 => {
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x4C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526AEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526AEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526AEE);
                edi = eax;
                self.m.w32(edi, (ebx));
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0xB));
                if fl_a == fl_b { pc = 0x526B4F; continue; }
                pc = 0x526B17;
                continue;
            }
            0x526B17 => {
                { let v = 0x1020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(4), (0x1000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526B28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526B28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526B28);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x1000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526B39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x526B39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526B39);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (esi));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x14), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                pc = 0x526B51;
                continue;
            }
            0x526B4F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526B51;
                continue;
            }
            0x526B51 => {
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                self.m.w32(ebp.wrapping_add(0x50), (edi));
                self.m.w32(ebp.wrapping_add(0x494), (ebx));
                self.m.w32(ebp.wrapping_add(0x498), (ebx));
                self.m.w8(ebp.wrapping_add(0x493), ((ebx & 0xFF)) as u8);
                self.m.w32(ebp.wrapping_add(0x54), (ebx));
                self.m.w32(ebp.wrapping_add(0x58), (ebx));
                self.m.w32(ebp.wrapping_add(0x5C), (ebx));
                self.m.w32(ebp.wrapping_add(0x60), (ebx));
                self.m.w32(ebp.wrapping_add(0x64), (ebx));
                self.m.w32(ebp.wrapping_add(0x68), (ebx));
                self.m.w32(ebp.wrapping_add(0x6C), (ebx));
                self.m.w32(ebp.wrapping_add(0x70), (ebx));
                self.m.w32(ebp.wrapping_add(0x74), (ebx));
                self.m.w32(ebp.wrapping_add(0x78), (ebx));
                self.m.w32(ebp.wrapping_add(0x7C), (ebx));
                self.m.w32(ebp.wrapping_add(0x80), (ebx));
                { let v = 0x72C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x84), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526BA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526BA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526BA5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x70C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526BB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x526BB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526BB6);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                esi = 0xFF;
                if fl_a == fl_b { pc = 0x526BDB; continue; }
                pc = 0x526BC2;
                continue;
            }
            0x526BC2 => {
                eax = edi;
                self.m.w16(edi, (1) as u16);
                self.m.w16(edi.wrapping_add(2), ((esi & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526BD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x526BD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526BD2);
                self.m.w16(edi.wrapping_add(0x708), ((ebx & 0xFFFF)) as u16);
                pc = 0x526BDD;
                continue;
            }
            0x526BDB => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526BDD;
                continue;
            }
            0x526BDD => {
                { let v = 0x72C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x88), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526BED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526BED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526BED);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x70C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526BFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x526BFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526BFE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x526C1E; continue; }
                pc = 0x526C05;
                continue;
            }
            0x526C05 => {
                eax = edi;
                self.m.w16(edi, (1) as u16);
                self.m.w16(edi.wrapping_add(2), ((esi & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526C15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x526C15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526C15);
                self.m.w16(edi.wrapping_add(0x708), ((ebx & 0xFFFF)) as u16);
                pc = 0x526C20;
                continue;
            }
            0x526C1E => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526C20;
                continue;
            }
            0x526C20 => {
                { let v = 0x72C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x8C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526C30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526C30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526C30);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x70C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526C41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x526C41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526C41);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x526C61; continue; }
                pc = 0x526C48;
                continue;
            }
            0x526C48 => {
                eax = edi;
                self.m.w16(edi, (1) as u16);
                self.m.w16(edi.wrapping_add(2), ((esi & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526C58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x526C58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526C58);
                self.m.w16(edi.wrapping_add(0x708), ((ebx & 0xFFFF)) as u16);
                pc = 0x526C63;
                continue;
            }
            0x526C61 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526C63;
                continue;
            }
            0x526C63 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_add(0x90), (edi));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x99;
                ecx = 0x5755D0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x526C88; continue; }
                pc = 0x526C83;
                continue;
            }
            0x526C83 => {
                ecx = 0x575590;
                pc = 0x526C88;
                continue;
            }
            0x526C88 => {
                self.m.w32(eax.wrapping_add(0x5C4), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x468), (esi));
                self.m.w32(ebp.wrapping_add(0x46C), (esi));
                self.m.w32(ebp.wrapping_add(0x470), (esi));
                self.m.w32(ebp.wrapping_add(0x484), (ebx));
                self.m.w32(ebp.wrapping_add(0x480), (ebx));
                self.m.w32(ebp.wrapping_add(0x264), (ebx));
                self.m.w32(ebp.wrapping_add(0x268), (ebx));
                self.m.w32(ebp.wrapping_add(0x270), (ebx));
                self.m.w32(ebp.wrapping_add(0x278), (ebx));
                self.m.w32(ebp.wrapping_add(0x27C), (ebx));
                self.m.w32(ebp.wrapping_add(0x3FC), (ebx));
                self.m.w32(ebp.wrapping_add(0x3F4), (esi));
                self.m.w32(ebp.wrapping_add(0x3F8), (esi));
                fl_a = self.m.r32(eax.wrapping_add(0x77BC)); fl_b = 0x2D0;
                ecx = esi.wrapping_add(0x11);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526D48; continue; }
                pc = 0x526CF4;
                continue;
            }
            0x526CF4 => {
                self.m.w32(ebp.wrapping_add(0x2B0), (ecx));
                self.m.w32(ebp.wrapping_add(0x280), (ecx));
                self.m.w32(ebp.wrapping_add(0x284), (0xF));
                self.m.w32(ebp.wrapping_add(0x288), (0xD));
                self.m.w32(ebp.wrapping_add(0x28C), (0xA));
                self.m.w32(ebp.wrapping_add(0x290), (0xC));
                self.m.w32(ebp.wrapping_add(0x294), (0xB));
                self.m.w32(ebp.wrapping_add(0x298), (9));
                self.m.w32(ebp.wrapping_add(0x29C), (0xE));
                pc = 0x526DA2;
                continue;
            }
            0x526D48 => {
                self.m.w32(ebp.wrapping_add(0x2B0), (0xC));
                self.m.w32(ebp.wrapping_add(0x280), (8));
                self.m.w32(ebp.wrapping_add(0x284), (7));
                self.m.w32(ebp.wrapping_add(0x288), (5));
                self.m.w32(ebp.wrapping_add(0x28C), (2));
                self.m.w32(ebp.wrapping_add(0x290), (4));
                self.m.w32(ebp.wrapping_add(0x294), (3));
                self.m.w32(ebp.wrapping_add(0x298), (1));
                self.m.w32(ebp.wrapping_add(0x29C), (6));
                pc = 0x526DA2;
                continue;
            }
            0x526DA2 => {
                fl_a = self.m.r32(eax.wrapping_add(0x77BC)); fl_b = 0x258;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526DBA; continue; }
                pc = 0x526DAE;
                continue;
            }
            0x526DAE => {
                self.m.w32(ebp.wrapping_add(0x2AC), (0xA));
                pc = 0x526DC4;
                continue;
            }
            0x526DBA => {
                self.m.w32(ebp.wrapping_add(0x2AC), (7));
                pc = 0x526DC4;
                continue;
            }
            0x526DC4 => {
                self.m.w32(ebp.wrapping_add(0x3F0), (1));
                eax = esi;
                self.m.w32(ebp.wrapping_add(0x38C), (eax));
                self.m.w32(ebp.wrapping_add(0x390), (eax));
                self.m.w32(ebp.wrapping_add(0x394), (eax));
                self.m.w32(ebp.wrapping_add(0x398), (eax));
                self.m.w32(ebp.wrapping_add(0x39C), (eax));
                self.m.w32(ebp.wrapping_add(0x3A0), (eax));
                self.m.w32(ebp.wrapping_add(0x3A4), (eax));
                edx = ebp.wrapping_add(0x38C);
                self.m.w32(edx.wrapping_add(0x1C), (eax));
                self.m.w32(edx.wrapping_add(0x20), (eax));
                self.m.w32(edx.wrapping_add(0x24), (eax));
                self.m.w32(edx.wrapping_add(0x28), (eax));
                self.m.w32(edx.wrapping_add(0x2C), (eax));
                ecx = esi;
                eax = ebp.wrapping_add(0x3BC);
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                self.m.w32(eax.wrapping_add(0x24), (ecx));
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                self.m.w32(eax.wrapping_add(0x2C), (ecx));
                self.m.w32(eax.wrapping_add(0x30), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x526E50; continue; }
                pc = 0x526E48;
                continue;
            }
            0x526E48 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x526E9D; continue; }
                pc = 0x526E50;
                continue;
            }
            0x526E50 => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                esi = (self.m.r8(ecx) as u32);
                edi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x44), (esi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x526E9A; continue; }
                pc = 0x526E62;
                continue;
            }
            0x526E62 => {
                pc = 0x526E70;
                continue;
            }
            0x526E70 => {
                esi = self.m.r32(ebp.wrapping_add(0x488));
                esi = self.m.r32(esi.wrapping_add(0x24));
                esi = (((self.m.r8(esi.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = esi;
                if fl_a == fl_b { pc = 0x526E8E; continue; }
                pc = 0x526E84;
                continue;
            }
            0x526E84 => {
                self.m.w32(eax, (edi));
                self.m.w32(edx, (ecx));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                pc = 0x526E8E;
                continue;
            }
            0x526E8E => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x44));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526E70; continue; }
                pc = 0x526E9A;
                continue;
            }
            0x526E9A => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x526E9D;
                continue;
            }
            0x526E9D => {
                ecx = ebp;
                self.m.w32(ebp.wrapping_add(0x474), (ebx));
                self.m.w32(ebp.wrapping_add(0xF0), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526EB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_528510(&mut r) { self.gen_bt.push(0x526EB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526EB4);
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526EBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5262d0(&mut r) { self.gen_bt.push(0x526EBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526EBB);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_add(0x260), (0x1F4));
                self.m.w32(ebp.wrapping_add(0x45C), (ebx));
                self.m.w32(ebp.wrapping_add(0x464), (ebx));
                self.m.w32(ebp.wrapping_add(0x460), (ebx));
                self.m.w32(ebp.wrapping_add(0x478), (ebx));
                self.m.w32(ebp.wrapping_add(0x418), (ebx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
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
                self.m.w32(ebp.wrapping_add(0x420), (eax));
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52744E; continue; }
                pc = 0x526F18;
                continue;
            }
            0x526F18 => {
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526F2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x526F2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526F2C);
                eax = self.m.r32(ebp.wrapping_add(0x2B0));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = eax; fl_b = 0xC;
                eax = eax.wrapping_sub(0xC);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0xA0;
                fl_a = eax; fl_b = 0;
                let addo = 0x8C;
                eax = eax.wrapping_add(0x8C);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x388), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edi = (self.m.r8(edx) as u32);
                esi = self.m.r32(ebp.wrapping_add(0x3AC));
                fl_a = esi; fl_b = ebx;
                edx = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526F71; continue; }
                pc = 0x526F61;
                continue;
            }
            0x526F61 => {
                ecx = ebp.wrapping_add(0x3AC);
                pc = 0x526F67;
                continue;
            }
            0x526F67 => {
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(ecx); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x526F67; continue; }
                pc = 0x526F71;
                continue;
            }
            0x526F71 => {
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x526F92; continue; }
                pc = 0x526F79;
                continue;
            }
            0x526F79 => {
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x526F8D; continue; }
                pc = 0x526F7D;
                continue;
            }
            0x526F7D => {
                ecx = ebp.wrapping_add(0x3AC);
                pc = 0x526F83;
                continue;
            }
            0x526F83 => {
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ecx); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x526F83; continue; }
                pc = 0x526F8D;
                continue;
            }
            0x526F8D => {
                ecx = edi.wrapping_sub(1);
                pc = 0x526F97;
                continue;
            }
            0x526F92 => {
                ecx = 1;
                pc = 0x526F97;
                continue;
            }
            0x526F97 => {
                self.m.w32(ebp.wrapping_add(0x2A8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x44));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x384), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526FB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x526FB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526FB0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526FBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x526FBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526FBE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0xC));
                if fl_a == fl_b { pc = 0x526FF9; continue; }
                pc = 0x526FD1;
                continue;
            }
            0x526FD1 => {
                edi = self.m.r32(ebp.wrapping_add(0x2B0));
                eax = self.m.r32(ebp.wrapping_add(0x384));
                fl_c = ((edi as u64) >> (32 - 6)) as u32 & 1;
                edi = edi.wrapping_shl(6 & 31);
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = 7;
                eax = eax.wrapping_sub(7);
                let addo = 2;
                edi = edi.wrapping_add(2);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x526FF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x526FF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x526FF1);
                self.m.w32(esi, (0x664144));
                pc = 0x526FFB;
                continue;
            }
            0x526FF9 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x526FFB;
                continue;
            }
            0x526FFB => {
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x18), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52700D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52700D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52700D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52701B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52701B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52701B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0xD));
                if fl_a == fl_b { pc = 0x527056; continue; }
                pc = 0x52702E;
                continue;
            }
            0x52702E => {
                eax = self.m.r32(ebp.wrapping_add(0x2B0));
                ecx = self.m.r32(esp.wrapping_add(0x44));
                edx = eax;
                fl_c = ((edx as u64) >> (32 - 5)) as u32 & 1;
                edx = edx.wrapping_shl(5 & 31);
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(6);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52704E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x52704E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52704E);
                self.m.w32(esi, (0x664144));
                pc = 0x527058;
                continue;
            }
            0x527056 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x527058;
                continue;
            }
            0x527058 => {
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x1C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52706A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52706A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52706A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527078);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x527078); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527078);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0xE));
                if fl_a == fl_b { pc = 0x5270B7; continue; }
                pc = 0x52708B;
                continue;
            }
            0x52708B => {
                edi = self.m.r32(ebp.wrapping_add(0x2A8));
                eax = self.m.r32(ebp.wrapping_add(0x388));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                edi = edi.wrapping_mul(self.m.r32(ebp.wrapping_add(0x2B0)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5270AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5270AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5270AF);
                self.m.w32(esi, (0x664144));
                pc = 0x5270B9;
                continue;
            }
            0x5270B7 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5270B9;
                continue;
            }
            0x5270B9 => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3C), (edi));
                { let v = 0x468; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x20), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5270CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5270CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5270CD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x448; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5270DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5270DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5270DE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0xF));
                if fl_a == fl_b { pc = 0x527127; continue; }
                pc = 0x5270F1;
                continue;
            }
            0x5270F1 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x732C));
                ecx = self.m.r32(ebp.wrapping_add(0x384));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x280));
                fl_a = ecx; fl_b = 3;
                ecx = ecx.wrapping_sub(3);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x2B0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x7328));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527125);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563fc0(&mut r) { self.gen_bt.push(0x527125); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527125);
                pc = 0x527129;
                continue;
            }
            0x527127 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x527129;
                continue;
            }
            0x527129 => {
                self.m.w32(esp.wrapping_add(0x3C), (edi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(ebp.wrapping_add(0x24), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2B0));
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x400), (eax));
                self.m.w32(ebp.wrapping_add(0x408), (eax));
                self.m.w32(ebp.wrapping_add(0x404), (ebx));
                eax = self.m.r32(edx.wrapping_add(0x7328));
                edx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5271C2; continue; }
                pc = 0x527170;
                continue;
            }
            0x527170 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5271C2; continue; }
                pc = 0x527174;
                continue;
            }
            0x527174 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5271C2; continue; }
                pc = 0x527179;
                continue;
            }
            0x527179 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5271C2; continue; }
                pc = 0x52717E;
                continue;
            }
            0x52717E => {
                esi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5271C2; continue; }
                pc = 0x527185;
                continue;
            }
            0x527185 => {
                edi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5271C2; continue; }
                pc = 0x52718C;
                continue;
            }
            0x52718C => {
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527194; continue; }
                pc = 0x527190;
                continue;
            }
            0x527190 => {
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x527194;
                continue;
            }
            0x527194 => {
                fl_a = edi; fl_b = ebx;
                esi = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52719E; continue; }
                pc = 0x52719A;
                continue;
            }
            0x52719A => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x52719E;
                continue;
            }
            0x52719E => {
                edi = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5271A7; continue; }
                pc = 0x5271A5;
                continue;
            }
            0x5271A5 => {
                eax = edi;
                pc = 0x5271A7;
                continue;
            }
            0x5271A7 => {
                edi = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5271B0; continue; }
                pc = 0x5271AE;
                continue;
            }
            0x5271AE => {
                edx = edi;
                pc = 0x5271B0;
                continue;
            }
            0x5271B0 => {
                { let v = self.m.r32(esp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5271C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5271C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5271C2);
                pc = 0x5271C2;
                continue;
            }
            0x5271C2 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x7328));
                ecx = self.m.r32(ebp.wrapping_add(0x1C));
                edx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527239; continue; }
                pc = 0x5271E7;
                continue;
            }
            0x5271E7 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527239; continue; }
                pc = 0x5271EB;
                continue;
            }
            0x5271EB => {
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527239; continue; }
                pc = 0x5271F0;
                continue;
            }
            0x5271F0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527239; continue; }
                pc = 0x5271F5;
                continue;
            }
            0x5271F5 => {
                esi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527239; continue; }
                pc = 0x5271FC;
                continue;
            }
            0x5271FC => {
                edi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527239; continue; }
                pc = 0x527203;
                continue;
            }
            0x527203 => {
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52720B; continue; }
                pc = 0x527207;
                continue;
            }
            0x527207 => {
                self.m.w32(esp.wrapping_add(0x14), (esi));
                pc = 0x52720B;
                continue;
            }
            0x52720B => {
                fl_a = edi; fl_b = ebx;
                esi = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527215; continue; }
                pc = 0x527211;
                continue;
            }
            0x527211 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x527215;
                continue;
            }
            0x527215 => {
                edi = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52721E; continue; }
                pc = 0x52721C;
                continue;
            }
            0x52721C => {
                eax = edi;
                pc = 0x52721E;
                continue;
            }
            0x52721E => {
                edi = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527227; continue; }
                pc = 0x527225;
                continue;
            }
            0x527225 => {
                edx = edi;
                pc = 0x527227;
                continue;
            }
            0x527227 => {
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527239);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x527239); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527239);
                pc = 0x527239;
                continue;
            }
            0x527239 => {
                ecx = self.m.r32(ebp.wrapping_add(0x20));
                esi = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                esi = self.m.r32(esi.wrapping_add(0x7328));
                edx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5272B3; continue; }
                pc = 0x52725E;
                continue;
            }
            0x52725E => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5272B3; continue; }
                pc = 0x527262;
                continue;
            }
            0x527262 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x24)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5272B3; continue; }
                pc = 0x527267;
                continue;
            }
            0x527267 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5272B3; continue; }
                pc = 0x52726C;
                continue;
            }
            0x52726C => {
                esi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5272B3; continue; }
                pc = 0x527273;
                continue;
            }
            0x527273 => {
                edi = self.m.r32(ecx.wrapping_add(0x20));
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5272B3; continue; }
                pc = 0x52727A;
                continue;
            }
            0x52727A => {
                fl_a = esi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527282; continue; }
                pc = 0x52727E;
                continue;
            }
            0x52727E => {
                self.m.w32(esp.wrapping_add(0x18), (esi));
                pc = 0x527282;
                continue;
            }
            0x527282 => {
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52728A; continue; }
                pc = 0x527286;
                continue;
            }
            0x527286 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x52728A;
                continue;
            }
            0x52728A => {
                edi = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527293; continue; }
                pc = 0x527291;
                continue;
            }
            0x527291 => {
                edi = eax;
                pc = 0x527293;
                continue;
            }
            0x527293 => {
                eax = self.m.r32(ecx.wrapping_add(0x28));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52729C; continue; }
                pc = 0x52729A;
                continue;
            }
            0x52729A => {
                eax = edx;
                pc = 0x52729C;
                continue;
            }
            0x52729C => {
                esi = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5272B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5272B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5272B3);
                pc = 0x5272B3;
                continue;
            }
            0x5272B3 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5272BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5272BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5272BA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5272C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5272C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5272C8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0x10));
                if fl_a == fl_b { pc = 0x5272F7; continue; }
                pc = 0x5272DB;
                continue;
            }
            0x5272DB => {
                { let v = 0x154; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                edi = 0x100;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5272EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5272EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5272EF);
                self.m.w32(esi, (0x664144));
                pc = 0x5272F9;
                continue;
            }
            0x5272F7 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5272F9;
                continue;
            }
            0x5272F9 => {
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x2C), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52730B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52730B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52730B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527319);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x527319); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527319);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0x11));
                if fl_a == fl_b { pc = 0x527346; continue; }
                pc = 0x52732C;
                continue;
            }
            0x52732C => {
                ecx = 8;
                { let v = 0xC0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52733E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x52733E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52733E);
                self.m.w32(esi, (0x664144));
                pc = 0x527348;
                continue;
            }
            0x527346 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x527348;
                continue;
            }
            0x527348 => {
                self.m.w32(esp.wrapping_add(0x3C), (0xFFFFFFFF));
                { let v = 0x3D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x34), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52735D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52735D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52735D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52736E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52736E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52736E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5273CA; continue; }
                pc = 0x527375;
                continue;
            }
            0x527375 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x730C));
                esi = self.m.r32(eax.wrapping_add(0x7328));
                eax = self.m.r32(eax.wrapping_add(4));
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(4), (eax));
                self.m.w32(edi.wrapping_add(0xC), (edx));
                self.m.w32(edi.wrapping_add(8), (esi));
                self.m.w32(edi, (ecx));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(edi.wrapping_add(0x24), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x10), (eax));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                self.m.w32(edi.wrapping_add(0x20), (ebx));
                self.m.w32(edi.wrapping_add(0x28), (ecx));
                self.m.w32(edi.wrapping_add(0x14), (eax));
                self.m.w32(edi.wrapping_add(0x2C), (ebx));
                self.m.w32(edi.wrapping_add(0x3B0), (ebx));
                pc = 0x5273CC;
                continue;
            }
            0x5273CA => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5273CC;
                continue;
            }
            0x5273CC => {
                { let v = 0x3D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x30), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5273D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5273D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5273D9);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5273EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5273EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5273EA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x527446; continue; }
                pc = 0x5273F1;
                continue;
            }
            0x5273F1 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x730C));
                esi = self.m.r32(eax.wrapping_add(0x7328));
                eax = self.m.r32(eax.wrapping_add(4));
                ecx = self.m.r32(ebp.wrapping_add(0x34));
                self.m.w32(edi.wrapping_add(4), (eax));
                self.m.w32(edi.wrapping_add(0xC), (edx));
                self.m.w32(edi.wrapping_add(8), (esi));
                self.m.w32(edi, (ecx));
                eax = self.m.r32(ecx.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                self.m.w32(edi.wrapping_add(0x24), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x10), (eax));
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                self.m.w32(edi.wrapping_add(0x20), (ebx));
                self.m.w32(edi.wrapping_add(0x28), (ecx));
                self.m.w32(edi.wrapping_add(0x14), (eax));
                self.m.w32(edi.wrapping_add(0x2C), (ebx));
                self.m.w32(edi.wrapping_add(0x3B0), (ebx));
                pc = 0x527448;
                continue;
            }
            0x527446 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x527448;
                continue;
            }
            0x527448 => {
                self.m.w32(ebp.wrapping_add(0x38), (edi));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                pc = 0x52744E;
                continue;
            }
            0x52744E => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xF368));
                fl_a = eax; fl_b = ebx;
                self.m.w32(ebp.wrapping_add(0x2A0), (eax));
                edi = 0x20;
                if fl_a != fl_b { pc = 0x52747A; continue; }
                pc = 0x52746C;
                continue;
            }
            0x52746C => {
                edx = self.m.r32(ebp.wrapping_add(0x2AC));
                self.m.w32(ebp.wrapping_add(0x2A0), (edx));
                pc = 0x527496;
                continue;
            }
            0x52747A => {
                edx = self.m.r32(ebp.wrapping_add(0x2A8));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52748C; continue; }
                pc = 0x527484;
                continue;
            }
            0x527484 => {
                self.m.w32(ebp.wrapping_add(0x2A0), (edx));
                pc = 0x527496;
                continue;
            }
            0x52748C => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527496; continue; }
                pc = 0x527490;
                continue;
            }
            0x527490 => {
                self.m.w32(ebp.wrapping_add(0x2A0), (edi));
                pc = 0x527496;
                continue;
            }
            0x527496 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xF36C));
                fl_a = eax; fl_b = esi;
                self.m.w32(ebp.wrapping_add(0x2A4), (eax));
                if fl_a != fl_b { pc = 0x5274B5; continue; }
                pc = 0x5274A9;
                continue;
            }
            0x5274A9 => {
                self.m.w32(ebp.wrapping_add(0x2A4), (7));
                pc = 0x5274D1;
                continue;
            }
            0x5274B5 => {
                edx = self.m.r32(ebp.wrapping_add(0x2A8));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5274C7; continue; }
                pc = 0x5274BF;
                continue;
            }
            0x5274BF => {
                self.m.w32(ebp.wrapping_add(0x2A4), (edx));
                pc = 0x5274D1;
                continue;
            }
            0x5274C7 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5274D1; continue; }
                pc = 0x5274CB;
                continue;
            }
            0x5274CB => {
                self.m.w32(ebp.wrapping_add(0x2A4), (edi));
                pc = 0x5274D1;
                continue;
            }
            0x5274D1 => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xF365)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w8(ebp.wrapping_add(0x414), ((eax & 0xFF)) as u8);
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5274FE; continue; }
                pc = 0x5274EB;
                continue;
            }
            0x5274EB => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(ecx);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0xF370)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(ecx.wrapping_add(0x10), (eax));
                pc = 0x5274FE;
                continue;
            }
            0x5274FE => {
                eax = self.m.r32(ebp.wrapping_add(0x2A4));
                fl_a = self.m.r32(ebp.wrapping_add(0x2A0)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x527512; continue; }
                pc = 0x52750C;
                continue;
            }
            0x52750C => {
                self.m.w32(ebp.wrapping_add(0x2A0), (eax));
                pc = 0x527512;
                continue;
            }
            0x527512 => {
                eax = ebp;
                self.m.w32(ebp.wrapping_add(0x434), (ebx));
                self.m.w32(ebp.wrapping_add(0x438), (esi));
                self.m.w32(ebp.wrapping_add(0x43C), (esi));
                self.m.w32(ebp.wrapping_add(0x440), (ebx));
                self.m.w32(ebp.wrapping_add(0x444), (ebx));
                self.m.w32(ebp.wrapping_add(0x424), (ebx));
                self.m.w32(ebp.wrapping_add(0x428), (ebx));
                self.m.w32(ebp.wrapping_add(0x448), (ebx));
                self.m.w32(ebp.wrapping_add(0x44C), (ebx));
                self.m.w32(ebp.wrapping_add(0x42C), (ebx));
                self.m.w32(ebp.wrapping_add(0x430), (ebx));
                self.m.w32(ebp.wrapping_add(0x40C), (ebx));
                self.m.w32(ebp.wrapping_add(0x410), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527567);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_528480(&mut r) { self.gen_bt.push(0x527567); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527567);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7794), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7798), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5275D5; continue; }
                pc = 0x52758D;
                continue;
            }
            0x52758D => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = esi;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x20000;
                fl_a = edx; fl_b = 0;
                ecx = edx;
                self.m.w32(eax.wrapping_add(0x779C), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x77A4), (0x20000));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x77C0));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                self.m.w32(eax.wrapping_add(0x77A0), (edx));
                pc = 0x527607;
                continue;
            }
            0x5275D5 => {
                ecx = 0xF8020000;
                self.m.w32(eax.wrapping_add(0x779C), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x77A4), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x77C0));
                let addo = 0x7FE;
                ecx = ecx.wrapping_add(0x7FE);
                fl_a = ecx; fl_b = addo;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x77A0), (ecx));
                pc = 0x527607;
                continue;
            }
            0x527607 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8CC4), (eax));
                self.m.w32(ecx.wrapping_add(0x8CBC), (eax));
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8CC8), (edi));
                self.m.w32(ecx.wrapping_add(0x8CC0), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8CD4), (eax));
                self.m.w32(ecx.wrapping_add(0x8CCC), (eax));
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8CD8), (edi));
                self.m.w32(ecx.wrapping_add(0x8CD0), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8CE4), (eax));
                self.m.w32(ecx.wrapping_add(0x8CDC), (eax));
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8CE8), (edi));
                self.m.w32(ecx.wrapping_add(0x8CE0), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8CF4), (eax));
                self.m.w32(ecx.wrapping_add(0x8CEC), (eax));
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x8CF8), (edi));
                self.m.w32(ecx.wrapping_add(0x8CF0), (edi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x77CC), (0x30D4));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x77C4));
                self.m.w32(eax.wrapping_add(0x77D0), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x33;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52774D; continue; }
                pc = 0x52772B;
                continue;
            }
            0x52772B => {
                ecx = self.m.r32(eax.wrapping_add(0x77C0));
                let addo = 0x2954;
                ecx = ecx.wrapping_add(0x2954);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x77CC), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x77D0), (0x2B8));
                pc = 0x52774D;
                continue;
            }
            0x52774D => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52780F; continue; }
                pc = 0x52775F;
                continue;
            }
            0x52775F => {
                { let v = 0x58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527766);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x527766); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527766);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527774);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x527774); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527774);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0x12));
                if fl_a == fl_b { pc = 0x5277A8; continue; }
                pc = 0x527787;
                continue;
            }
            0x527787 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x7328));
                ecx = eax.wrapping_add(0x33C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x7324));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5277A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540440(&mut r) { self.gen_bt.push(0x5277A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5277A6);
                pc = 0x5277AA;
                continue;
            }
            0x5277A8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5277AA;
                continue;
            }
            0x5277AA => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x540), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5277C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5277C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5277C4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5277D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5277D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5277D5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0x13));
                if fl_a == fl_b { pc = 0x5277FD; continue; }
                pc = 0x5277E8;
                continue;
            }
            0x5277E8 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5277FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x5277FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5277FB);
                pc = 0x5277FF;
                continue;
            }
            0x5277FD => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5277FF;
                continue;
            }
            0x5277FF => {
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x544), (eax));
                pc = 0x52780F;
                continue;
            }
            0x52780F => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(0xD924)) as u32);
                self.m.w32(eax.wrapping_add(0x7370), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x527869; continue; }
                pc = 0x527838;
                continue;
            }
            0x527838 => {
                let addo = 0x450;
                ecx = ecx.wrapping_add(0x450);
                fl_a = ecx; fl_b = addo;
                pc = 0x527840;
                continue;
            }
            0x527840 => {
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x527863; continue; }
                pc = 0x527844;
                continue;
            }
            0x527844 => {
                edi = self.m.r32(ebp.wrapping_add(0x488));
                edi = self.m.r32(edi.wrapping_add(0x24));
                edi = (self.m.r8(edi.wrapping_add(0x44C)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0xBB8;
                ecx = ecx.wrapping_add(0xBB8);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527840; continue; }
                pc = 0x527861;
                continue;
            }
            0x527861 => {
                pc = 0x527869;
                continue;
            }
            0x527863 => {
                self.m.w32(edx.wrapping_add(0x7370), (esi));
                pc = 0x527869;
                continue;
            }
            0x527869 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x4624), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x7EF4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527887);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53cab0(&mut r) { self.gen_bt.push(0x527887); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527887);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52789C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5220b0(&mut r) { self.gen_bt.push(0x52789C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52789C);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = esi;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0x100;
                fl_a = ecx; fl_b = 0;
                let addo = 0x700;
                ecx = ecx.wrapping_add(0x700);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x5C8), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD774));
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD774));
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x5CC), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x5D4), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x5D8), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x5DC), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7E48), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x5D0), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EA8), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7EC0), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7ED8), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EAC), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7EC4), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7EDC), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EB0), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7EC8), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7EE0), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EB4), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7ECC), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7EE4), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EB8), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7ED0), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7EE8), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EBC), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7ED4), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7EEC), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x45E0), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x45E4), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x45E8), (ebx));
                edi = self.m.r32(ebp.wrapping_add(0x488));
                ecx = 0x64;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x7780));
                ecx = ecx.wrapping_sub(self.m.r32(edi.wrapping_add(0x7780)));
                eax = 0x51EB851F;
                ecx = ecx.wrapping_mul(self.m.r32(edi.wrapping_add(0x77C4)));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                self.m.w32(edi.wrapping_add(0x5E0), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x5E0)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x527A85; continue; }
                pc = 0x527A70;
                continue;
            }
            0x527A70 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x17A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527A85; continue; }
                pc = 0x527A7F;
                continue;
            }
            0x527A7F => {
                self.m.w32(eax.wrapping_add(0x5E0), (ebx));
                pc = 0x527A85;
                continue;
            }
            0x527A85 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x5E0));
                edx = self.m.r32(ecx.wrapping_add(0x77A4));
                let addo = 0xA0;
                eax = eax.wrapping_add(0xA0);
                fl_a = eax; fl_b = addo;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = 0x3000000;
                edx = edx.wrapping_add(0x3000000);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527AAB; continue; }
                pc = 0x527AA9;
                continue;
            }
            0x527AA9 => {
                eax = edx;
                pc = 0x527AAB;
                continue;
            }
            0x527AAB => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w32(ecx.wrapping_add(0x77A8), (eax));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x11F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527AD7; continue; }
                pc = 0x527AC0;
                continue;
            }
            0x527AC0 => {
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 0x28;
                eax = eax.wrapping_add(0x28);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527AD7; continue; }
                pc = 0x527ACD;
                continue;
            }
            0x527ACD => {
                self.m.w32(ecx.wrapping_add(0x77A8), (0x7FD70000));
                pc = 0x527AD7;
                continue;
            }
            0x527AD7 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = (((self.m.r16(eax.wrapping_add(0x77AA)) as u32) as u16 as i16 as i32) as u32);
                let addo = 0x28;
                ecx = ecx.wrapping_add(0x28);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x5E4), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x5F8), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x5E0));
                self.m.w32(eax.wrapping_add(0x5E8), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x5EC), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD955)) as u32);
                self.m.w32(eax.wrapping_add(0x45D4), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD958)) as u32);
                self.m.w32(eax.wrapping_add(0x45D8), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD957)) as u32);
                self.m.w32(eax.wrapping_add(0x45DC), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                esi = 1;
                self.m.w32(eax.wrapping_add(0x5F0), (esi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x5F4), (0x64));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x5FC), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x379C));
                let addo = 0x360C;
                eax = eax.wrapping_add(0x360C);
                fl_a = eax; fl_b = addo;
                ecx = 5;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527BB8; continue; }
                pc = 0x527BA3;
                continue;
            }
            0x527BA3 => {
                edx = self.m.r32(eax.wrapping_add(0x190));
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)), (ebx));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x190)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x190), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x190)); fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x527BA3; continue; }
                pc = 0x527BB8;
                continue;
            }
            0x527BB8 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x379C));
                let addo = 0x360C;
                eax = eax.wrapping_add(0x360C);
                fl_a = eax; fl_b = addo;
                edx = ecx.wrapping_add(1);
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527BDA; continue; }
                pc = 0x527BD1;
                continue;
            }
            0x527BD1 => {
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)), (esi));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x190)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x190), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x190)); fl_b = addo;
                pc = 0x527BDA;
                continue;
            }
            0x527BDA => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edi = (self.m.r8(ecx.wrapping_add(0xD938)) as u32);
                eax = 0x64;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x527C1A; continue; }
                pc = 0x527BF3;
                continue;
            }
            0x527BF3 => {
                self.m.w8(ecx.wrapping_add(0xD938), (0x64) as u8);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD939), ((ebx & 0xFF)) as u8);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD93A), ((ebx & 0xFF)) as u8);
                pc = 0x527C52;
                continue;
            }
            0x527C1A => {
                edi = (self.m.r8(ecx.wrapping_add(0xD939)) as u32);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x527C3E; continue; }
                pc = 0x527C25;
                continue;
            }
            0x527C25 => {
                edx = ecx;
                let addo = (((eax & 0xFF)) & 0xFF);
                { let v = ((self.m.r8(edx.wrapping_add(0xD939)) as u32).wrapping_add((eax & 0xFF))) as u8; self.m.w8(edx.wrapping_add(0xD939), v); }
                fl_a = (((self.m.r8(edx.wrapping_add(0xD939)) as u32)) & 0xFF); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w8(edx.wrapping_add(0xD93A), ((ebx & 0xFF)) as u8);
                pc = 0x527C52;
                continue;
            }
            0x527C3E => {
                ecx = (self.m.r8(ecx.wrapping_add(0xD93A)) as u32);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x527C54; continue; }
                pc = 0x527C49;
                continue;
            }
            0x527C49 => {
                edx = self.m.r32(edx.wrapping_add(0x24));
                let addo = (((eax & 0xFF)) & 0xFF);
                { let v = ((self.m.r8(edx.wrapping_add(0xD93A)) as u32).wrapping_add((eax & 0xFF))) as u8; self.m.w8(edx.wrapping_add(0xD93A), v); }
                fl_a = (((self.m.r8(edx.wrapping_add(0xD93A)) as u32)) & 0xFF); fl_b = addo;
                pc = 0x527C52;
                continue;
            }
            0x527C52 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x527C54;
                continue;
            }
            0x527C54 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD96B)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x527C6D; continue; }
                pc = 0x527C65;
                continue;
            }
            0x527C65 => {
                self.m.w8(ecx.wrapping_add(0xD96A), ((eax & 0xFF)) as u8);
                pc = 0x527C7E;
                continue;
            }
            0x527C6D => {
                edx = (self.m.r8(ecx.wrapping_add(0xD96A)) as u32);
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x527C7E; continue; }
                pc = 0x527C78;
                continue;
            }
            0x527C78 => {
                self.m.w8(ecx.wrapping_add(0xD96A), ((ebx & 0xFF)) as u8);
                pc = 0x527C7E;
                continue;
            }
            0x527C7E => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(ecx.wrapping_add(0xD938)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x4114));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527CBA; continue; }
                pc = 0x527C9B;
                continue;
            }
            0x527C9B => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527CBA; continue; }
                pc = 0x527C9F;
                continue;
            }
            0x527C9F => {
                if fl_a == fl_b { pc = 0x527CBA; continue; }
                pc = 0x527CA1;
                continue;
            }
            0x527CA1 => {
                edx = self.m.r32(eax.wrapping_add(0x4114));
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x3F84), (esi));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x4114)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x4114), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x4114)); fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x527CA1; continue; }
                pc = 0x527CBA;
                continue;
            }
            0x527CBA => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(ecx.wrapping_add(0xD939)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x4114));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527D09; continue; }
                pc = 0x527CD7;
                continue;
            }
            0x527CD7 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527D09; continue; }
                pc = 0x527CDB;
                continue;
            }
            0x527CDB => {
                if fl_a == fl_b { pc = 0x527D09; continue; }
                pc = 0x527CDD;
                continue;
            }
            0x527CDD => {
                edx = 2;
                pc = 0x527CF0;
                continue;
            }
            0x527CF0 => {
                edi = self.m.r32(eax.wrapping_add(0x4114));
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                self.m.w32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x3F84), (edx));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x4114)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x4114), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x4114)); fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x527CF0; continue; }
                pc = 0x527D09;
                continue;
            }
            0x527D09 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(ecx.wrapping_add(0xD93A)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x4114));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527D4A; continue; }
                pc = 0x527D26;
                continue;
            }
            0x527D26 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527D4A; continue; }
                pc = 0x527D2A;
                continue;
            }
            0x527D2A => {
                if fl_a == fl_b { pc = 0x527D4A; continue; }
                pc = 0x527D2C;
                continue;
            }
            0x527D2C => {
                edx = 4;
                pc = 0x527D31;
                continue;
            }
            0x527D31 => {
                edi = self.m.r32(eax.wrapping_add(0x4114));
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                self.m.w32(eax.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x3F84), (edx));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x4114)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x4114), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x4114)); fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x527D31; continue; }
                pc = 0x527D4A;
                continue;
            }
            0x527D4A => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(ecx.wrapping_add(0xD96A)) as u32);
                edx = self.m.r32(eax.wrapping_add(0x4114));
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527D89; continue; }
                pc = 0x527D67;
                continue;
            }
            0x527D67 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527D89; continue; }
                pc = 0x527D6B;
                continue;
            }
            0x527D6B => {
                if fl_a == fl_b { pc = 0x527D89; continue; }
                pc = 0x527D6D;
                continue;
            }
            0x527D6D => {
                pc = 0x527D70;
                continue;
            }
            0x527D70 => {
                edx = self.m.r32(eax.wrapping_add(0x4114));
                fl_a = ecx; fl_b = esi;
                ecx = ecx.wrapping_sub(esi);
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x3F84), (ebx));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x4114)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x4114), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x4114)); fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x527D70; continue; }
                pc = 0x527D89;
                continue;
            }
            0x527D89 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x3AC4));
                let addo = 0x3934;
                eax = eax.wrapping_add(0x3934);
                fl_a = eax; fl_b = addo;
                edx = ecx.wrapping_add(1);
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527DAB; continue; }
                pc = 0x527DA2;
                continue;
            }
            0x527DA2 => {
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)), (ebx));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x190)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x190), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x190)); fl_b = addo;
                pc = 0x527DAB;
                continue;
            }
            0x527DAB => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x3AC4));
                let addo = 0x3934;
                eax = eax.wrapping_add(0x3934);
                fl_a = eax; fl_b = addo;
                edx = ecx.wrapping_add(1);
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527DCD; continue; }
                pc = 0x527DC4;
                continue;
            }
            0x527DC4 => {
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)), (esi));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x190)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x190), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x190)); fl_b = addo;
                pc = 0x527DCD;
                continue;
            }
            0x527DCD => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x527DD0;
                continue;
            }
            0x527DD0 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x443C));
                let addo = 0x42AC;
                eax = eax.wrapping_add(0x42AC);
                fl_a = eax; fl_b = addo;
                edi = ecx.wrapping_add(1);
                fl_a = edi; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527DF2; continue; }
                pc = 0x527DE9;
                continue;
            }
            0x527DE9 => {
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)), (edx));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x190)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x190), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x190)); fl_b = addo;
                pc = 0x527DF2;
                continue;
            }
            0x527DF2 => {
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527DD0; continue; }
                pc = 0x527DF9;
                continue;
            }
            0x527DF9 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x72D8), (0x10000));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x527E23; continue; }
                pc = 0x527E17;
                continue;
            }
            0x527E17 => {
                self.m.w32(eax.wrapping_add(0x72DC), (0x10000000));
                pc = 0x527E32;
                continue;
            }
            0x527E23 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD988));
                self.m.w32(eax.wrapping_add(0x72DC), (edx));
                pc = 0x527E32;
                continue;
            }
            0x527E32 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x527E55; continue; }
                pc = 0x527E3D;
                continue;
            }
            0x527E3D => {
                ecx = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax.wrapping_add(0x72DC));
                edx = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x72D8));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527E55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x527E55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527E55);
                pc = 0x527E55;
                continue;
            }
            0x527E55 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x8140), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xF361)) as u32);
                self.m.w32(eax.wrapping_add(0x764C), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7640), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xF363)) as u32);
                self.m.w32(eax.wrapping_add(0x7644), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xF364)) as u32);
                self.m.w32(eax.wrapping_add(0x7648), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7390), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7394), (0x10000));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = ebp;
                self.m.w32(edx.wrapping_add(0x7398), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527EDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_528690(&mut r) { self.gen_bt.push(0x527EDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527EDE);
                esi = 1;
                pc = 0x527EF0;
                continue;
            }
            0x527EF0 => {
                edi = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x4D;
                ecx = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527F14; continue; }
                pc = 0x527F04;
                continue;
            }
            0x527F04 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527F09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ffc0(&mut r) { self.gen_bt.push(0x527F09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527F09);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > 0) as u32) & 0xFF);
                eax = ecx;
                pc = 0x527F19;
                continue;
            }
            0x527F14 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527F19);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ffc0(&mut r) { self.gen_bt.push(0x527F19); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527F19);
                pc = 0x527F19;
                continue;
            }
            0x527F19 => {
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x527F39; continue; }
                pc = 0x527F1D;
                continue;
            }
            0x527F1D => {
                eax = self.m.r32(edi.wrapping_add(0x3DEC));
                edx = eax.wrapping_add(1);
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x527F39; continue; }
                pc = 0x527F2B;
                continue;
            }
            0x527F2B => {
                self.m.w32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x3C5C), (esi));
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0x3DEC)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0x3DEC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x3DEC)); fl_b = addo;
                pc = 0x527F39;
                continue;
            }
            0x527F39 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x527EF0; continue; }
                pc = 0x527F41;
                continue;
            }
            0x527F41 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x44), (eax));
                eax = self.m.r32(ecx.wrapping_add(0xD990));
                ecx = self.m.r32(esp.wrapping_add(0x44));
                edx = 4;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527F6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x527F6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527F6E);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x514), (eax));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD990)); fl_b = ebx;
                if fl_a <= fl_b { pc = 0x527FB3; continue; }
                pc = 0x527F90;
                continue;
            }
            0x527F90 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x514));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0xD990));
                if fl_a < fl_b { pc = 0x527F90; continue; }
                pc = 0x527FB3;
                continue;
            }
            0x527FB3 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x44), (eax));
                eax = self.m.r32(ecx.wrapping_add(0xD994));
                ecx = self.m.r32(esp.wrapping_add(0x44));
                edx = 4;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x527FE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x527FE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x527FE0);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x518), (eax));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD994)); fl_b = ebx;
                if fl_a <= fl_b { pc = 0x528033; continue; }
                pc = 0x528002;
                continue;
            }
            0x528002 => {
                pc = 0x528010;
                continue;
            }
            0x528010 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x518));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0xD994));
                if fl_a < fl_b { pc = 0x528010; continue; }
                pc = 0x528033;
                continue;
            }
            0x528033 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x51C));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x528111; continue; }
                pc = 0x528047;
                continue;
            }
            0x528047 => {
                self.m.w32(eax, (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                esi = self.m.r32(ecx.wrapping_add(0x51C));
                edi = self.m.r32(esi.wrapping_add(0xC));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = edi;
                if fl_a <= fl_b { pc = 0x528065; continue; }
                pc = 0x528060;
                continue;
            }
            0x528060 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528065);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x528065); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528065);
                pc = 0x528065;
                continue;
            }
            0x528065 => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x44), (eax));
                if fl_a <= fl_b { pc = 0x52807A; continue; }
                pc = 0x528071;
                continue;
            }
            0x528071 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528076);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x528076); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528076);
                eax = self.m.r32(esp.wrapping_add(0x44));
                pc = 0x52807A;
                continue;
            }
            0x52807A => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528089);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5370c0(&mut r) { self.gen_bt.push(0x528089); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528089);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x51C));
                self.m.w32(ecx.wrapping_add(0x14), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                esi = self.m.r32(edx.wrapping_add(0x51C));
                edi = self.m.r32(esi.wrapping_add(0x20));
                let addo = 0x18;
                esi = esi.wrapping_add(0x18);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = edi;
                if fl_a <= fl_b { pc = 0x5280B4; continue; }
                pc = 0x5280AF;
                continue;
            }
            0x5280AF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5280B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x5280B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5280B4);
                pc = 0x5280B4;
                continue;
            }
            0x5280B4 => {
                edx = self.m.r32(esi.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x44), (edx));
                if fl_a <= fl_b { pc = 0x5280C9; continue; }
                pc = 0x5280C0;
                continue;
            }
            0x5280C0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5280C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x5280C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5280C5);
                edx = self.m.r32(esp.wrapping_add(0x44));
                pc = 0x5280C9;
                continue;
            }
            0x5280C9 => {
                fl_a = edx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5280FD; continue; }
                pc = 0x5280CD;
                continue;
            }
            0x5280CD => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_mul(4);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x24), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5280F6; continue; }
                pc = 0x5280E6;
                continue;
            }
            0x5280E6 => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5280F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x5280F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5280F3);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5280F6;
                continue;
            }
            0x5280F6 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esi.wrapping_add(8), (ecx));
                pc = 0x5280FD;
                continue;
            }
            0x5280FD => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x51C));
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x28), (edi));
                pc = 0x528114;
                continue;
            }
            0x528111 => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                pc = 0x528114;
                continue;
            }
            0x528114 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x9890), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x9894), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x9898), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x989C), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x98A0), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x98A4), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x98A8), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x98AC), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x98B0), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x6C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x98B4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528193);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x528193); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528193);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5281A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5281A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5281A1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0x14));
                if fl_a == fl_b { pc = 0x5281C3; continue; }
                pc = 0x5281B4;
                continue;
            }
            0x5281B4 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5281C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563d40(&mut r) { self.gen_bt.push(0x5281C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5281C1);
                pc = 0x5281C5;
                continue;
            }
            0x5281C3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5281C5;
                continue;
            }
            0x5281C5 => {
                self.m.w32(esp.wrapping_add(0x3C), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x530), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5281EC; continue; }
                pc = 0x5281E0;
                continue;
            }
            0x5281E0 => {
                eax = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5281EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5281EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5281EC);
                pc = 0x5281EC;
                continue;
            }
            0x5281EC => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x52826E; continue; }
                pc = 0x5281FE;
                continue;
            }
            0x5281FE => {
                { let v = 0x324; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528208);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x528208); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528208);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x304; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528219);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x528219); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528219);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0x15));
                if fl_a == fl_b { pc = 0x528263; continue; }
                pc = 0x52822C;
                continue;
            }
            0x52822C => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                edi = self.m.r32(ebp.wrapping_add(0x48C));
                ecx = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528244);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55b280(&mut r) { self.gen_bt.push(0x528244); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528244);
                self.m.w32(esi.wrapping_add(0x300), (edi));
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                self.m.w32(esi, (0x669C28));
                self.m.w32(esi.wrapping_add(0x30), (0x669C44));
                self.m.w32(esp.wrapping_add(0x3C), (edi));
                self.m.w32(ebp.wrapping_add(8), (esi));
                pc = 0x5282B7;
                continue;
            }
            0x528263 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3C), (edi));
                self.m.w32(ebp.wrapping_add(8), (esi));
                pc = 0x5282B7;
                continue;
            }
            0x52826E => {
                { let v = 0x320; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528278);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x528278); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528278);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528289);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x528289); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528289);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0x16));
                if fl_a == fl_b { pc = 0x5282AE; continue; }
                pc = 0x52829C;
                continue;
            }
            0x52829C => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5282AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55b280(&mut r) { self.gen_bt.push(0x5282AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5282AC);
                pc = 0x5282B0;
                continue;
            }
            0x5282AE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5282B0;
                continue;
            }
            0x5282B0 => {
                self.m.w32(esp.wrapping_add(0x3C), (edi));
                self.m.w32(ebp.wrapping_add(8), (eax));
                pc = 0x5282B7;
                continue;
            }
            0x5282B7 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(ebp.wrapping_add(0x98), (ebx));
                self.m.w32(ebp.wrapping_add(0x9C), (ebx));
                self.m.w32(ebp.wrapping_add(0xA0), (ebx));
                self.m.w32(ebp.wrapping_add(0xA4), (ebx));
                self.m.w32(ebp.wrapping_add(0xA8), (ebx));
                self.m.w32(ebp.wrapping_add(0xAC), (ebx));
                self.m.w32(ebp.wrapping_add(0xB0), (ebx));
                self.m.w32(ebp.wrapping_add(0xB4), (ebx));
                self.m.w32(ebp.wrapping_add(0xB8), (ebx));
                self.m.w32(ebp.wrapping_add(0xBC), (ebx));
                self.m.w32(ebp.wrapping_add(0xC0), (ebx));
                self.m.w32(ebp.wrapping_add(0xC4), (ebx));
                self.m.w32(ebp.wrapping_add(0xC8), (ebx));
                self.m.w32(ebp.wrapping_add(0xCC), (ebx));
                if fl_a == fl_b { pc = 0x528331; continue; }
                pc = 0x528313;
                continue;
            }
            0x528313 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52832D; continue; }
                pc = 0x528324;
                continue;
            }
            0x528324 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x49C)); fl_b = 0xD;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x528331; continue; }
                pc = 0x52832D;
                continue;
            }
            0x52832D => {
                eax = edi;
                pc = 0x528333;
                continue;
            }
            0x528331 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x528333;
                continue;
            }
            0x528333 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EF0), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x4B0), (ecx));
                self.m.w32(ebp.wrapping_add(0x4AC), (ebx));
                self.m.w32(ebp.wrapping_add(0xE0), (ebx));
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(edx.wrapping_add(0xF340));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                self.m.w32(ebp.wrapping_add(0xEC), (edx));
                eax = self.m.r32(eax.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0xF34C), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x48));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x484), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52838F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_532330(&mut r) { self.gen_bt.push(0x52838F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x52838F);
                esi = self.m.r32(ebp.wrapping_add(0x488));
                edi = self.m.r32(ebp.wrapping_add(0x4C));
                let addo = 0x8168;
                esi = esi.wrapping_add(0x8168);
                fl_a = esi; fl_b = addo;
                ecx = 0x2E5;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebp.wrapping_add(0x48));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5283C5; continue; }
                pc = 0x5283B3;
                continue;
            }
            0x5283B3 => {
                edx = (self.m.r8(ecx) as u32);
                esi = esi.rotate_left(3 & 31);
                fl_a = esi; fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5283B3; continue; }
                pc = 0x5283C5;
                continue;
            }
            0x5283C5 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x48));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5283D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5283D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5283D5);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x274), (eax));
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x528435; continue; }
                pc = 0x5283EB;
                continue;
            }
            0x5283EB => {
                { let v = 0x208; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5283F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5283F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x5283F5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x1E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528406);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x528406); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528406);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x44), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3C), (0x17));
                if fl_a == fl_b { pc = 0x528427; continue; }
                pc = 0x528419;
                continue;
            }
            0x528419 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528425);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_567770(&mut r) { self.gen_bt.push(0x528425); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x526500, 0x528425);
                pc = 0x528429;
                continue;
            }
            0x528427 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x528429;
                continue;
            }
            0x528429 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x548), (eax));
                pc = 0x528435;
                continue;
            }
            0x528435 => {
                ecx = self.m.r32(esp.wrapping_add(0x34));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
