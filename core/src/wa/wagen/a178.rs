//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5e003c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e003c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E003C, 0);
        let mut pc = 0x5E003Cu32;
        loop {
            match pc {
            0x5E003C => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E004D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5E004D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E003C, 0x5E004D);
                { let v = self.m.r32(ebp.wrapping_add(0x28)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E006D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dfc9a(&mut r) { self.gen_bt.push(0x5E006D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E003C, 0x5E006D);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E007D; continue; }
                pc = 0x5E0076;
                continue;
            }
            0x5E0076 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5E007D;
                continue;
            }
            0x5E007D => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e007f (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e007f(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E007F, 0);
        let mut pc = 0x5E007Fu32;
        loop {
            match pc {
            0x5E007F => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0091);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5E0091); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E007F, 0x5E0091);
                ebx = self.m.r32(ebp.wrapping_add(8));
                eax = ebx.wrapping_add(1);
                fl_a = eax; fl_b = 0x100;
                if fl_a > fl_b { pc = 0x5E00AD; continue; }
                pc = 0x5E009E;
                continue;
            }
            0x5E009E => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                eax = self.m.r32(eax.wrapping_add(0xC8));
                eax = (self.m.r16(eax.wrapping_add(ebx.wrapping_mul(2))) as u32);
                pc = 0x5E0122;
                continue;
            }
            0x5E00AD => {
                self.m.w32(ebp.wrapping_add(8), (ebx));
                fl_c = (((self.m.r32(ebp.wrapping_add(8)) as i32) >> (8 - 1)) as u32) & 1;
                { let v = ((((self.m.r32(ebp.wrapping_add(8)) as i32) >> (8 & 31)) as u32)); self.m.w32(ebp.wrapping_add(8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E00C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e556a(&mut r) { self.gen_bt.push(0x5E00C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E007F, 0x5E00C6);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E00DE; continue; }
                pc = 0x5E00CC;
                continue;
            }
            0x5E00CC => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_add(8)) as u32)) & 0xFF);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(8), ((eax & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_sub(7), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_sub(6), (0) as u8);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E00E8;
                continue;
            }
            0x5E00DE => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w8(ebp.wrapping_sub(8), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_sub(7), (0) as u8);
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                pc = 0x5E00E8;
                continue;
            }
            0x5E00E8 => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x18);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0107);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e02ed(&mut r) { self.gen_bt.push(0x5E0107); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E007F, 0x5E0107);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E011E; continue; }
                pc = 0x5E010E;
                continue;
            }
            0x5E010E => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0xC)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5E011A; continue; }
                pc = 0x5E0113;
                continue;
            }
            0x5E0113 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = (self.m.r32(eax.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(eax.wrapping_add(0x70), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5E011A;
                continue;
            }
            0x5E011A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E0132;
                continue;
            }
            0x5E011E => {
                eax = (self.m.r16(ebp.wrapping_sub(4)) as u32);
                pc = 0x5E0122;
                continue;
            }
            0x5E0122 => {
                eax = eax & self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(0xC)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E0132; continue; }
                pc = 0x5E012B;
                continue;
            }
            0x5E012B => {
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5E0132;
                continue;
            }
            0x5E0132 => {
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

    /// WA 0x5e0135 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0135(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0135, 0);
        let mut pc = 0x5E0135u32;
        loop {
            match pc {
            0x5E0135 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                eax = self.m.r32(0x6B2510);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a != fl_b { pc = 0x5E018E; continue; }
                pc = 0x5E0154;
                continue;
            }
            0x5E0154 => {
                eax = ebp.wrapping_sub(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61F55C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A270);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0168);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0168); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E0168);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0174; continue; }
                pc = 0x5E016C;
                continue;
            }
            0x5E016C => {
                self.m.w32(0x6B2510, (esi));
                pc = 0x5E01A8;
                continue;
            }
            0x5E0174 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E017A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E017A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E017A);
                fl_a = eax; fl_b = 0x78;
                if fl_a != fl_b { pc = 0x5E0189; continue; }
                pc = 0x5E017F;
                continue;
            }
            0x5E017F => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B2510, (eax));
                pc = 0x5E018E;
                continue;
            }
            0x5E0189 => {
                eax = self.m.r32(0x6B2510);
                pc = 0x5E018E;
                continue;
            }
            0x5E018E => {
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x5E0266; continue; }
                pc = 0x5E0197;
                continue;
            }
            0x5E0197 => {
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0266; continue; }
                pc = 0x5E019F;
                continue;
            }
            0x5E019F => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x5E0290; continue; }
                pc = 0x5E01A8;
                continue;
            }
            0x5E01A8 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                if fl_a != fl_b { pc = 0x5E01B8; continue; }
                pc = 0x5E01B0;
                continue;
            }
            0x5E01B0 => {
                eax = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x18), (eax));
                pc = 0x5E01B8;
                continue;
            }
            0x5E01B8 => {
                esi = self.m.r32(0x61A3CC);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x20)); fl_b = ebx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(8).wrapping_add(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E01DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E01DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E01DB);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0290; continue; }
                pc = 0x5E01E5;
                continue;
            }
            0x5E01E5 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E0223; continue; }
                pc = 0x5E01E7;
                continue;
            }
            0x5E01E7 => {
                fl_a = edi; fl_b = 0x7FFFFFF0;
                if fl_a > fl_b { pc = 0x5E0223; continue; }
                pc = 0x5E01EF;
                continue;
            }
            0x5E01EF => {
                eax = edi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(8);
                fl_a = eax; fl_b = 0x400;
                if fl_a > fl_b { pc = 0x5E020D; continue; }
                pc = 0x5E01FA;
                continue;
            }
            0x5E01FA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E01FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9900(&mut r) { self.gen_bt.push(0x5E01FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E01FF);
                eax = esp;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0221; continue; }
                pc = 0x5E0205;
                continue;
            }
            0x5E0205 => {
                self.m.w32(eax, (0xCCCC));
                pc = 0x5E021E;
                continue;
            }
            0x5E020D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0213);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5E0213); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E0213);
                fl_a = eax; fl_b = ebx;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5E0221; continue; }
                pc = 0x5E0218;
                continue;
            }
            0x5E0218 => {
                self.m.w32(eax, (0xDDDD));
                pc = 0x5E021E;
                continue;
            }
            0x5E021E => {
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                pc = 0x5E0221;
                continue;
            }
            0x5E0221 => {
                ebx = eax;
                pc = 0x5E0223;
                continue;
            }
            0x5E0223 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0290; continue; }
                pc = 0x5E0227;
                continue;
            }
            0x5E0227 => {
                eax = edi.wrapping_add(edi.wrapping_mul(1));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0233);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5E0233); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E0233);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0245);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0245); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E0245);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E025A; continue; }
                pc = 0x5E0249;
                continue;
            }
            0x5E0249 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A270);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0257);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0257); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E0257);
                self.m.w32(ebp.wrapping_sub(8), (eax));
                pc = 0x5E025A;
                continue;
            }
            0x5E025A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0260);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5a8a(&mut r) { self.gen_bt.push(0x5E0260); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E0260);
                eax = self.m.r32(ebp.wrapping_sub(8));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E02DB;
                continue;
            }
            0x5E0266 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E0275; continue; }
                pc = 0x5E026D;
                continue;
            }
            0x5E026D => {
                eax = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(ebp.wrapping_add(0x1C), (eax));
                pc = 0x5E0275;
                continue;
            }
            0x5E0275 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E0282; continue; }
                pc = 0x5E027A;
                continue;
            }
            0x5E027A => {
                eax = self.m.r32(edi);
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x18), (eax));
                pc = 0x5E0282;
                continue;
            }
            0x5E0282 => {
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E028A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec070(&mut r) { self.gen_bt.push(0x5E028A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E028A);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5E0294; continue; }
                pc = 0x5E0290;
                continue;
            }
            0x5E0290 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E02DB;
                continue;
            }
            0x5E0294 => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x5E02B7; continue; }
                pc = 0x5E0299;
                continue;
            }
            0x5E0299 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E02AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec0b7(&mut r) { self.gen_bt.push(0x5E02AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E02AB);
                esi = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0290; continue; }
                pc = 0x5E02B4;
                continue;
            }
            0x5E02B4 => {
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                pc = 0x5E02B7;
                continue;
            }
            0x5E02B7 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A26C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E02CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E02CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E02CC);
                fl_a = esi; fl_b = ebx;
                edi = eax;
                if fl_a == fl_b { pc = 0x5E02D9; continue; }
                pc = 0x5E02D2;
                continue;
            }
            0x5E02D2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E02D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5E02D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E02D8);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E02D9;
                continue;
            }
            0x5E02D9 => {
                eax = edi;
                pc = 0x5E02DB;
                continue;
            }
            0x5E02DB => {
                esp = ebp.wrapping_sub(0x14);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E02EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5E02EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0135, 0x5E02EB);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e02ed (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e02ed(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E02ED, 0);
        let mut pc = 0x5E02EDu32;
        loop {
            match pc {
            0x5E02ED => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E02FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1803(&mut r) { self.gen_bt.push(0x5E02FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E02ED, 0x5E02FE);
                { let v = self.m.r32(ebp.wrapping_add(0x24)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E031B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0135(&mut r) { self.gen_bt.push(0x5E031B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E02ED, 0x5E031B);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E032B; continue; }
                pc = 0x5E0324;
                continue;
            }
            0x5E0324 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                { let v = (self.m.r32(ecx.wrapping_add(0x70)) & 0xFFFFFFFD); self.m.w32(ecx.wrapping_add(0x70), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x70)); fl_b = 0;
                pc = 0x5E032B;
                continue;
            }
            0x5E032B => {
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e032d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e032d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E032D, 0);
        let mut pc = 0x5E032Du32;
        loop {
            match pc {
            0x5E032D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E0331;
                continue;
            }
            0x5E0331 => {
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E033A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0f65(&mut r) { self.gen_bt.push(0x5E033A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E032D, 0x5E033A);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5E0368; continue; }
                pc = 0x5E0341;
                continue;
            }
            0x5E0341 => {
                fl_a = self.m.r32(0x6B2514); fl_b = eax;
                if fl_a <= fl_b { pc = 0x5E0368; continue; }
                pc = 0x5E0349;
                continue;
            }
            0x5E0349 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0350);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0350); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E032D, 0x5E0350);
                eax = esi.wrapping_add(0x3E8);
                fl_a = eax; fl_b = self.m.r32(0x6B2514);
                if fl_a <= fl_b { pc = 0x5E0361; continue; }
                pc = 0x5E035E;
                continue;
            }
            0x5E035E => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E0361;
                continue;
            }
            0x5E0361 => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                esi = eax;
                if fl_a != fl_b { pc = 0x5E0331; continue; }
                pc = 0x5E0368;
                continue;
            }
            0x5E0368 => {
                eax = edi;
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

    /// WA 0x5e036d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e036d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E036D, 0);
        let mut pc = 0x5E036Du32;
        loop {
            match pc {
            0x5E036D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E0371;
                continue;
            }
            0x5E0371 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0380);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0db9(&mut r) { self.gen_bt.push(0x5E0380); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E036D, 0x5E0380);
                edi = eax;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5E03B0; continue; }
                pc = 0x5E0389;
                continue;
            }
            0x5E0389 => {
                fl_a = self.m.r32(0x6B2514); fl_b = eax;
                if fl_a <= fl_b { pc = 0x5E03B0; continue; }
                pc = 0x5E0391;
                continue;
            }
            0x5E0391 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0398);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0398); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E036D, 0x5E0398);
                eax = esi.wrapping_add(0x3E8);
                fl_a = eax; fl_b = self.m.r32(0x6B2514);
                if fl_a <= fl_b { pc = 0x5E03A9; continue; }
                pc = 0x5E03A6;
                continue;
            }
            0x5E03A6 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E03A9;
                continue;
            }
            0x5E03A9 => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                esi = eax;
                if fl_a != fl_b { pc = 0x5E0371; continue; }
                pc = 0x5E03B0;
                continue;
            }
            0x5E03B0 => {
                eax = edi;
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

    /// WA 0x5e0400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0400, 0);
        let mut pc = 0x5E0400u32;
        loop {
            match pc {
            0x5E0400 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E0404;
                continue;
            }
            0x5E0404 => {
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0415);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0cb2(&mut r) { self.gen_bt.push(0x5E0415); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0400, 0x5E0415);
                edi = eax;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5E044B; continue; }
                pc = 0x5E041E;
                continue;
            }
            0x5E041E => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5E044B; continue; }
                pc = 0x5E0424;
                continue;
            }
            0x5E0424 => {
                fl_a = self.m.r32(0x6B2514); fl_b = eax;
                if fl_a <= fl_b { pc = 0x5E044B; continue; }
                pc = 0x5E042C;
                continue;
            }
            0x5E042C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0433);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0433); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0400, 0x5E0433);
                eax = esi.wrapping_add(0x3E8);
                fl_a = eax; fl_b = self.m.r32(0x6B2514);
                if fl_a <= fl_b { pc = 0x5E0444; continue; }
                pc = 0x5E0441;
                continue;
            }
            0x5E0441 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E0444;
                continue;
            }
            0x5E0444 => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                esi = eax;
                if fl_a != fl_b { pc = 0x5E0404; continue; }
                pc = 0x5E044B;
                continue;
            }
            0x5E044B => {
                eax = edi;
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

    /// WA 0x5e0489 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0489(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0489, 0);
        let mut pc = 0x5E0489u32;
        loop {
            match pc {
            0x5E0450 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681788; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E045C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E045C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0489, 0x5E045C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E0461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0489, 0x5E0461);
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
                self.m.ctx = (0x5E0489, 0x5E046E);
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
                self.m.ctx = (0x5E0489, 0x5E0483);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E0488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0489, 0x5E0488);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E0489 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E048E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E048E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0489, 0x5E048E);
                eax = self.m.r32(eax.wrapping_add(0x7C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0497; continue; }
                pc = 0x5E0495;
                continue;
            }
            0x5E0495 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0497);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0497); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0489, 0x5E0497);
                pc = 0x5E0497;
                continue;
            }
            0x5E0497 => {
                pc = 0x5E0450;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e049c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e049c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E049C, 0);
        let mut pc = 0x5E049Cu32;
        loop {
            match pc {
            0x5E0450 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681788; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E045C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E045C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E049C, 0x5E045C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E0461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E049C, 0x5E0461);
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
                self.m.ctx = (0x5E049C, 0x5E046E);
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
                self.m.ctx = (0x5E049C, 0x5E0483);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0488);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E0488); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E049C, 0x5E0488);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E049C => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6817A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E04A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E04A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E049C, 0x5E04A8);
                { let v = self.m.r32(0x6B2518); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E04B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5E04B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E049C, 0x5E04B3);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E04CE; continue; }
                pc = 0x5E04B8;
                continue;
            }
            0x5E04B8 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E04BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E04BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E049C, 0x5E04BE);
                pc = 0x5E04C7;
                continue;
            }
            0x5E04C7 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                pc = 0x5E04CE;
                continue;
            }
            0x5E04CE => {
                pc = 0x5E0450;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e0550 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0550(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0550, 0);
        let mut pc = 0x5E0550u32;
        loop {
            match pc {
            0x5E0550 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = (((self.m.r16(ecx) as u32)) & 0xFFFF); fl_b = ((0x5A4D) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5E055E; continue; }
                pc = 0x5E055B;
                continue;
            }
            0x5E055B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E055E => {
                eax = self.m.r32(ecx.wrapping_add(0x3C));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax); fl_b = 0x4550;
                if fl_a != fl_b { pc = 0x5E055B; continue; }
                pc = 0x5E056B;
                continue;
            }
            0x5E056B => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r16(eax.wrapping_add(0x18)) as u32)) & 0xFFFF); fl_b = ((0x10B) & 0xFFFF);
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

    /// WA 0x5e0580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0580, 0);
        let mut pc = 0x5E0580u32;
        loop {
            match pc {
            0x5E0580 => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(0x3C));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = (self.m.r16(ecx.wrapping_add(0x14)) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r16(ecx.wrapping_add(6)) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x18);
                if fl_a == 0 { pc = 0x5E05BC; continue; }
                pc = 0x5E059E;
                continue;
            }
            0x5E059E => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5E05A2;
                continue;
            }
            0x5E05A2 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edi; fl_b = ecx;
                if fl_a < fl_b { pc = 0x5E05B2; continue; }
                pc = 0x5E05A9;
                continue;
            }
            0x5E05A9 => {
                ebx = self.m.r32(eax.wrapping_add(8));
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a < fl_b { pc = 0x5E05BE; continue; }
                pc = 0x5E05B2;
                continue;
            }
            0x5E05B2 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 0x28;
                eax = eax.wrapping_add(0x28);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = esi;
                if fl_a < fl_b { pc = 0x5E05A2; continue; }
                pc = 0x5E05BC;
                continue;
            }
            0x5E05BC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E05BE;
                continue;
            }
            0x5E05BE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5e05d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e05d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E05D0, 0);
        let mut pc = 0x5E05D0u32;
        loop {
            match pc {
            0x5E05D0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = 0xFFFFFFFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6817C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D9760; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x696330);
                { let v = (self.m.r32(ebp.wrapping_sub(8)) ^ eax); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = 0;
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                self.m.w32(ebp.wrapping_sub(0x18), (esp));
                self.m.w32(ebp.wrapping_sub(4), (0));
                { let v = 0x400000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0614);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0550(&mut r) { self.gen_bt.push(0x5E0614); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E05D0, 0x5E0614);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0670; continue; }
                pc = 0x5E061B;
                continue;
            }
            0x5E061B => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = 0x400000;
                eax = eax.wrapping_sub(0x400000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x400000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E062E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0580(&mut r) { self.gen_bt.push(0x5E062E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E05D0, 0x5E062E);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0670; continue; }
                pc = 0x5E0635;
                continue;
            }
            0x5E0635 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                eax = !eax;
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E0670 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x5e0b7b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0b7b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0B7B, 0);
        let mut pc = 0x5E0B7Bu32;
        loop {
            match pc {
            0x5E0B7B => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681808; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0B87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E0B87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0B87);
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                { let v = self.m.r32(0x6B2540); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0B97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcb59(&mut r) { self.gen_bt.push(0x5E0B97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0B97);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = eax;
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5E0BF1; continue; }
                pc = 0x5E0B9E;
                continue;
            }
            0x5E0B9E => {
                eax = ebp.wrapping_sub(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0BA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d23a6(&mut r) { self.gen_bt.push(0x5E0BA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0BA7);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5E0BB9; continue; }
                pc = 0x5E0BAC;
                continue;
            }
            0x5E0BAC => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0BB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E0BB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0BB6);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E0BB9;
                continue;
            }
            0x5E0BB9 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 1;
                if fl_a == fl_b { pc = 0x5E0BE0; continue; }
                pc = 0x5E0BBF;
                continue;
            }
            0x5E0BBF => {
                { let v = 0x61D7E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0BCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0BCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0BCA);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5E0BE0; continue; }
                pc = 0x5E0BCE;
                continue;
            }
            0x5E0BCE => {
                { let v = 0x61F560; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A2E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0BDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0BDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0BDA);
                esi = eax;
                fl_a = esi; fl_b = edi;
                if fl_a != fl_b { pc = 0x5E0BE5; continue; }
                pc = 0x5E0BE0;
                continue;
            }
            0x5E0BE0 => {
                esi = 0x5E0B6B;
                pc = 0x5E0BE5;
                continue;
            }
            0x5E0BE5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0BEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcae2(&mut r) { self.gen_bt.push(0x5E0BEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0BEB);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B2540, (eax));
                pc = 0x5E0BF1;
                continue;
            }
            0x5E0BF1 => {
                self.m.w32(ebp.wrapping_sub(4), (edi));
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0BFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0BFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0BFC);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                pc = 0x5E0C30;
                continue;
            }
            0x5E0C30 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0C3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E0C3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0B7B, 0x5E0C3F);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e0c40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0c40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0C40, 0);
        let mut pc = 0x5E0C40u32;
        loop {
            match pc {
            0x5E0C40 => {
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681828; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0C4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E0C4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0C4C);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x38), (ebx));
                self.m.w32(ebp.wrapping_sub(0x2C), (ebx));
                self.m.w32(ebp.wrapping_sub(0x1C), (ebx));
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                self.m.w32(ebp.wrapping_sub(0x28), (ebx));
                self.m.w32(ebp.wrapping_sub(0x20), (ebx));
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0C67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5E0C67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0C67);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0C70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e146a(&mut r) { self.gen_bt.push(0x5E0C70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0C70);
                self.m.w32(ebp.wrapping_sub(0x20), (eax));
                eax = ebp.wrapping_sub(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0C7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1424(&mut r) { self.gen_bt.push(0x5E0C7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0C7C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0C8E; continue; }
                pc = 0x5E0C81;
                continue;
            }
            0x5E0C81 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0C8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E0C8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0C8B);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E0C8E;
                continue;
            }
            0x5E0C8E => {
                eax = ebp.wrapping_sub(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0C97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e13bc(&mut r) { self.gen_bt.push(0x5E0C97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0C97);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0CA9; continue; }
                pc = 0x5E0C9C;
                continue;
            }
            0x5E0C9C => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0CA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E0CA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0CA6);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E0CA9;
                continue;
            }
            0x5E0CA9 => {
                eax = ebp.wrapping_sub(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0CB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e13f0(&mut r) { self.gen_bt.push(0x5E0CB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0CB2);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0CC4; continue; }
                pc = 0x5E0CB7;
                continue;
            }
            0x5E0CB7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0CC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E0CC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0CC1);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E0CC4;
                continue;
            }
            0x5E0CC4 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0CC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5eb8c6(&mut r) { self.gen_bt.push(0x5E0CC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0CC9);
                self.m.w32(ebp.wrapping_sub(0x34), (eax));
                self.m.w32(0x6B25F4, (ebx));
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                self.m.w32(0x696C14, (edi));
                self.m.w32(0x696C08, (edi));
                { let v = 0x61F588; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0CEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec560(&mut r) { self.gen_bt.push(0x5E0CEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0CEB);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = eax;
                self.m.w32(ebp.wrapping_sub(0x3C), (esi));
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0D71; continue; }
                pc = 0x5E0CF5;
                continue;
            }
            0x5E0CF5 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5E0D71; continue; }
                pc = 0x5E0CF9;
                continue;
            }
            0x5E0CF9 => {
                eax = self.m.r32(0x6B25F8);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0D23; continue; }
                pc = 0x5E0D02;
                continue;
            }
            0x5E0D02 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ddbf0(&mut r) { self.gen_bt.push(0x5E0D09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D09);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0E5C; continue; }
                pc = 0x5E0D13;
                continue;
            }
            0x5E0D13 => {
                eax = self.m.r32(0x6B25F8);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0D23; continue; }
                pc = 0x5E0D1C;
                continue;
            }
            0x5E0D1C => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5E0D22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D22);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E0D23;
                continue;
            }
            0x5E0D23 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5E0D29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D29);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5E0D30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D30);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B25F8, (eax));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0E5C; continue; }
                pc = 0x5E0D3F;
                continue;
            }
            0x5E0D3F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9670(&mut r) { self.gen_bt.push(0x5E0D46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D46);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(0x6B25F8); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d147c(&mut r) { self.gen_bt.push(0x5E0D54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D54);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0E63; continue; }
                pc = 0x5E0D5F;
                continue;
            }
            0x5E0D5F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E0D69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D69);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E0E63;
                continue;
            }
            0x5E0D71 => {
                eax = self.m.r32(0x6B25F8);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0D87; continue; }
                pc = 0x5E0D7A;
                continue;
            }
            0x5E0D7A => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5E0D80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D80);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x6B25F8, (ebx));
                pc = 0x5E0D87;
                continue;
            }
            0x5E0D87 => {
                { let v = 0x6B2548; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A274);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0D92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0D92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0D92);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5E0E5C; continue; }
                pc = 0x5E0D9A;
                continue;
            }
            0x5E0D9A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                self.m.w32(0x6B25F4, (ecx));
                eax = self.m.r32(0x6B2548);
                eax = eax.wrapping_mul(0x3C);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                fl_a = (((self.m.r16(0x6B258E) as u32)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5E0DC5; continue; }
                pc = 0x5E0DB7;
                continue;
            }
            0x5E0DB7 => {
                edx = self.m.r32(0x6B259C);
                edx = edx.wrapping_mul(0x3C);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x5E0DC5;
                continue;
            }
            0x5E0DC5 => {
                fl_a = (((self.m.r16(0x6B25E2) as u32)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a == fl_b { pc = 0x5E0DE8; continue; }
                pc = 0x5E0DCE;
                continue;
            }
            0x5E0DCE => {
                eax = self.m.r32(0x6B25F0);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0DE8; continue; }
                pc = 0x5E0DD7;
                continue;
            }
            0x5E0DD7 => {
                self.m.w32(ebp.wrapping_sub(0x24), (ecx));
                fl_a = eax; fl_b = self.m.r32(0x6B259C);
                eax = eax.wrapping_sub(self.m.r32(0x6B259C));
                eax = eax.wrapping_mul(0x3C);
                self.m.w32(ebp.wrapping_sub(0x28), (eax));
                pc = 0x5E0DEE;
                continue;
            }
            0x5E0DE8 => {
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                self.m.w32(ebp.wrapping_sub(0x28), (ebx));
                pc = 0x5E0DEE;
                continue;
            }
            0x5E0DEE => {
                eax = ebp.wrapping_sub(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                { let v = self.m.r32(eax); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6B254C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x34)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(0x61A3D8);
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0E0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0E0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0E0C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0E1F; continue; }
                pc = 0x5E0E10;
                continue;
            }
            0x5E0E10 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x30)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E0E1F; continue; }
                pc = 0x5E0E15;
                continue;
            }
            0x5E0E15 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                eax = self.m.r32(eax);
                self.m.w8(eax.wrapping_add(0x3F), ((ebx & 0xFF)) as u8);
                pc = 0x5E0E26;
                continue;
            }
            0x5E0E1F => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                eax = self.m.r32(eax);
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                pc = 0x5E0E26;
                continue;
            }
            0x5E0E26 => {
                eax = ebp.wrapping_sub(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                { let v = self.m.r32(eax.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6B25A0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x34)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0E40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E0E40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0E40);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0E54; continue; }
                pc = 0x5E0E44;
                continue;
            }
            0x5E0E44 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x30)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E0E54; continue; }
                pc = 0x5E0E49;
                continue;
            }
            0x5E0E49 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w8(eax.wrapping_add(0x3F), ((ebx & 0xFF)) as u8);
                pc = 0x5E0E5C;
                continue;
            }
            0x5E0E54 => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                eax = self.m.r32(eax.wrapping_add(4));
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                pc = 0x5E0E5C;
                continue;
            }
            0x5E0E5C => {
                self.m.w32(ebp.wrapping_sub(0x2C), (1));
                pc = 0x5E0E63;
                continue;
            }
            0x5E0E63 => {
                edi = self.m.r32(ebp.wrapping_sub(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0E6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1464(&mut r) { self.gen_bt.push(0x5E0E6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0E6B);
                self.m.w32(eax, (edi));
                edi = self.m.r32(ebp.wrapping_sub(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0E75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1458(&mut r) { self.gen_bt.push(0x5E0E75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0E75);
                self.m.w32(eax, (edi));
                edi = self.m.r32(ebp.wrapping_sub(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0E7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e145e(&mut r) { self.gen_bt.push(0x5E0E7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0E7F);
                self.m.w32(eax, (edi));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0E8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0eef(&mut r) { self.gen_bt.push(0x5E0E8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0E8D);
                fl_a = self.m.r32(ebp.wrapping_sub(0x2C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E0F83; continue; }
                pc = 0x5E0E96;
                continue;
            }
            0x5E0E96 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_sub(0x20));
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0EA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d224a(&mut r) { self.gen_bt.push(0x5E0EA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0EA5);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0EB9; continue; }
                pc = 0x5E0EAC;
                continue;
            }
            0x5E0EAC => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0EB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E0EB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0EB6);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E0EB9;
                continue;
            }
            0x5E0EB9 => {
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x2D) & 0xFF);
                if fl_a != fl_b { pc = 0x5E0EC9; continue; }
                pc = 0x5E0EC1;
                continue;
            }
            0x5E0EC1 => {
                self.m.w32(ebp.wrapping_sub(0x38), (1));
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E0EC9;
                continue;
            }
            0x5E0EC9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0ECF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5182(&mut r) { self.gen_bt.push(0x5E0ECF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0ECF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_mul(0xE10);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x5E0ED9;
                continue;
            }
            0x5E0ED9 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x2B) & 0xFF);
                if fl_a == fl_b { pc = 0x5E0EE7; continue; }
                pc = 0x5E0EDF;
                continue;
            }
            0x5E0EDF => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x5E0EF8; continue; }
                pc = 0x5E0EE3;
                continue;
            }
            0x5E0EE3 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x39) & 0xFF);
                if (fl_a as u8 as i8) > (fl_b as u8 as i8) { pc = 0x5E0EF8; continue; }
                pc = 0x5E0EE7;
                continue;
            }
            0x5E0EE7 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E0ED9;
                continue;
            }
            0x5E0EF8 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x3A) & 0xFF);
                if fl_a != fl_b { pc = 0x5E0F35; continue; }
                pc = 0x5E0EFD;
                continue;
            }
            0x5E0EFD => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0F04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5182(&mut r) { self.gen_bt.push(0x5E0F04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0F04);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_mul(0x3C);
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)).wrapping_add(eax)); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = addo;
                pc = 0x5E0F12;
                continue;
            }
            0x5E0F0D => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x39) & 0xFF);
                if (fl_a as u8 as i8) > (fl_b as u8 as i8) { pc = 0x5E0F18; continue; }
                pc = 0x5E0F11;
                continue;
            }
            0x5E0F11 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E0F12;
                continue;
            }
            0x5E0F12 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x5E0F0D; continue; }
                pc = 0x5E0F18;
                continue;
            }
            0x5E0F18 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x3A) & 0xFF);
                if fl_a != fl_b { pc = 0x5E0F35; continue; }
                pc = 0x5E0F1D;
                continue;
            }
            0x5E0F1D => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0F24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5182(&mut r) { self.gen_bt.push(0x5E0F24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0F24);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)).wrapping_add(eax)); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = addo;
                pc = 0x5E0F2F;
                continue;
            }
            0x5E0F2A => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x39) & 0xFF);
                if (fl_a as u8 as i8) > (fl_b as u8 as i8) { pc = 0x5E0F35; continue; }
                pc = 0x5E0F2E;
                continue;
            }
            0x5E0F2E => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E0F2F;
                continue;
            }
            0x5E0F2F => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x30) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x5E0F2A; continue; }
                pc = 0x5E0F35;
                continue;
            }
            0x5E0F35 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x38)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0F3D; continue; }
                pc = 0x5E0F3A;
                continue;
            }
            0x5E0F3A => {
                fl_a = 0; fl_b = self.m.r32(ebp.wrapping_sub(0x1C));
                { let v = (0u32.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x1C)))); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                pc = 0x5E0F3D;
                continue;
            }
            0x5E0F3D => {
                eax = (((self.m.r8(esi) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(ebp.wrapping_sub(0x24), (eax));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E0F6A; continue; }
                pc = 0x5E0F47;
                continue;
            }
            0x5E0F47 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0F54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d224a(&mut r) { self.gen_bt.push(0x5E0F54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0F54);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0F6F; continue; }
                pc = 0x5E0F5B;
                continue;
            }
            0x5E0F5B => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0F65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E0F65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0F65);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E0F6F;
                continue;
            }
            0x5E0F6A => {
                eax = self.m.r32(edi.wrapping_add(4));
                self.m.w8(eax, ((ebx & 0xFF)) as u8);
                pc = 0x5E0F6F;
                continue;
            }
            0x5E0F6F => {
                esi = self.m.r32(ebp.wrapping_sub(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0F77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1464(&mut r) { self.gen_bt.push(0x5E0F77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0F77);
                self.m.w32(eax, (esi));
                esi = self.m.r32(ebp.wrapping_sub(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0F81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1458(&mut r) { self.gen_bt.push(0x5E0F81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0F81);
                self.m.w32(eax, (esi));
                pc = 0x5E0F83;
                continue;
            }
            0x5E0F83 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0F88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E0F88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0C40, 0x5E0F88);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e0eef (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0eef(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0EEF, 0);
        let mut pc = 0x5E0EEFu32;
        loop {
            match pc {
            0x5E0EEF => {
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E0EF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5E0EF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0EEF, 0x5E0EF6);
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

    /// WA 0x5e0f89 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e0f89(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E0F89, 0);
        let mut pc = 0x5E0F89u32;
        loop {
            match pc {
            0x5E0F89 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 1;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x10));
                esi = eax;
                eax = edi;
                if fl_a != fl_b { pc = 0x5E10A0; continue; }
                pc = 0x5E0FA7;
                continue;
            }
            0x5E0FA7 => {
                eax = eax & 0x80000003;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5E0FB3; continue; }
                pc = 0x5E0FAE;
                continue;
            }
            0x5E0FAE => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5E0FB3;
                continue;
            }
            0x5E0FB3 => {
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x5E0FC4; continue; }
                pc = 0x5E0FB8;
                continue;
            }
            0x5E0FB8 => {
                eax = edi;
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E0FBE)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5E0FE3; continue; }
                pc = 0x5E0FC4;
                continue;
            }
            0x5E0FC4 => {
                eax = edi.wrapping_add(0x76C);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = 0x190;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E0FD0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E0FE3; continue; }
                pc = 0x5E0FD6;
                continue;
            }
            0x5E0FD6 => {
                eax = esi;
                fl_c = ((eax as u64) >> (32 - 2)) as u32 & 1;
                eax = eax.wrapping_shl(2 & 31);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(eax.wrapping_add(0x696CF0));
                pc = 0x5E0FEE;
                continue;
            }
            0x5E0FE3 => {
                eax = esi;
                fl_c = ((eax as u64) >> (32 - 2)) as u32 & 1;
                eax = eax.wrapping_shl(2 & 31);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(eax.wrapping_add(0x696CBC));
                pc = 0x5E0FEE;
                continue;
            }
            0x5E0FEE => {
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                eax = edi.wrapping_add(0x12B);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = edi.wrapping_sub(1);
                edi = 0x190;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E1000)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (eax));
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E100E)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(ebp.wrapping_sub(8));
                edi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                ebx = edx;
                eax = edi.wrapping_sub(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = edi;
                edx = edx.wrapping_mul(0x16D);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x63DB);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E103B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(ebp.wrapping_add(0x14));
                eax = eax.wrapping_mul(7);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = self.m.r32(ebp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(0x18));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E1053; continue; }
                pc = 0x5E104D;
                continue;
            }
            0x5E104D => {
                esi = esi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(7);
                pc = 0x5E1055;
                continue;
            }
            0x5E1053 => {
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                pc = 0x5E1055;
                continue;
            }
            0x5E1055 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = 5;
                if fl_a != fl_b { pc = 0x5E10DF; continue; }
                pc = 0x5E105F;
                continue;
            }
            0x5E105F => {
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5E1071; continue; }
                pc = 0x5E1065;
                continue;
            }
            0x5E1065 => {
                eax = edi;
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E106B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5E108E; continue; }
                pc = 0x5E1071;
                continue;
            }
            0x5E1071 => {
                eax = edi.wrapping_add(0x76C);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = 0x190;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E107D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E108E; continue; }
                pc = 0x5E1083;
                continue;
            }
            0x5E1083 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(0x696CF4));
                pc = 0x5E1097;
                continue;
            }
            0x5E108E => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(0x696CC0));
                pc = 0x5E1097;
                continue;
            }
            0x5E1097 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E10DF; continue; }
                pc = 0x5E109B;
                continue;
            }
            0x5E109B => {
                fl_a = esi; fl_b = 7;
                esi = esi.wrapping_sub(7);
                pc = 0x5E10DF;
                continue;
            }
            0x5E10A0 => {
                eax = eax & 0x80000003;
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5E10AC; continue; }
                pc = 0x5E10A7;
                continue;
            }
            0x5E10A7 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                eax = eax | 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5E10AC;
                continue;
            }
            0x5E10AC => {
                if (fl_a.wrapping_sub(fl_b) as u32) != 0 { pc = 0x5E10BA; continue; }
                pc = 0x5E10AE;
                continue;
            }
            0x5E10AE => {
                eax = edi;
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E10B4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5E10D5; continue; }
                pc = 0x5E10BA;
                continue;
            }
            0x5E10BA => {
                eax = edi.wrapping_add(0x76C);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = 0x190;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5E10C6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E10D5; continue; }
                pc = 0x5E10CC;
                continue;
            }
            0x5E10CC => {
                esi = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x696CF0));
                pc = 0x5E10DC;
                continue;
            }
            0x5E10D5 => {
                esi = self.m.r32(esi.wrapping_mul(4).wrapping_add(0x696CBC));
                pc = 0x5E10DC;
                continue;
            }
            0x5E10DC => {
                let addo = self.m.r32(ebp.wrapping_add(0x1C));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_add(0x1C)));
                fl_a = esi; fl_b = addo;
                pc = 0x5E10DF;
                continue;
            }
            0x5E10DF => {
                ecx = ecx.wrapping_mul(0x3C);
                let addo = self.m.r32(ebp.wrapping_add(0x20));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x20)));
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x3C);
                let addo = self.m.r32(ebp.wrapping_add(0x24));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x24)));
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x3E8);
                let addo = self.m.r32(ebp.wrapping_add(0x28));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0x28)));
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 1;
                if fl_a != fl_b { pc = 0x5E110E; continue; }
                pc = 0x5E10FA;
                continue;
            }
            0x5E10FA => {
                self.m.w32(0x696C0C, (esi));
                self.m.w32(0x696C10, (ecx));
                self.m.w32(0x696C08, (edi));
                pc = 0x5E1179;
                continue;
            }
            0x5E110E => {
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x696C18, (esi));
                self.m.w32(0x696C1C, (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1123);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e13f0(&mut r) { self.gen_bt.push(0x5E1123); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0F89, 0x5E1123);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E1137; continue; }
                pc = 0x5E1128;
                continue;
            }
            0x5E1128 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1134);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E1134); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E0F89, 0x5E1134);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E1137;
                continue;
            }
            0x5E1137 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                eax = eax.wrapping_mul(0x3E8);
                let addo = eax;
                { let v = (self.m.r32(0x696C1C).wrapping_add(eax)); self.m.w32(0x696C1C, v); }
                fl_a = self.m.r32(0x696C1C); fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x5E115A; continue; }
                pc = 0x5E1148;
                continue;
            }
            0x5E1148 => {
                let addo = 0x5265C00;
                { let v = (self.m.r32(0x696C1C).wrapping_add(0x5265C00)); self.m.w32(0x696C1C, v); }
                fl_a = self.m.r32(0x696C1C); fl_b = addo;
                { let v = (self.m.r32(0x696C18).wrapping_sub(1)); self.m.w32(0x696C18, v); }
                fl_a = self.m.r32(0x696C18); fl_b = 0;
                pc = 0x5E1173;
                continue;
            }
            0x5E115A => {
                eax = 0x5265C00;
                fl_a = self.m.r32(0x696C1C); fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E1173; continue; }
                pc = 0x5E1167;
                continue;
            }
            0x5E1167 => {
                fl_a = self.m.r32(0x696C1C); fl_b = eax;
                { let v = (self.m.r32(0x696C1C).wrapping_sub(eax)); self.m.w32(0x696C1C, v); }
                { let v = (self.m.r32(0x696C18).wrapping_add(1)); self.m.w32(0x696C18, v); }
                fl_a = self.m.r32(0x696C18); fl_b = 0;
                pc = 0x5E1173;
                continue;
            }
            0x5E1173 => {
                self.m.w32(0x696C14, (edi));
                pc = 0x5E1179;
                continue;
            }
            0x5E1179 => {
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

    /// WA 0x5e117e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e117e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E117E, 0);
        let mut pc = 0x5E117Eu32;
        loop {
            match pc {
            0x5E117E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1191);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e13bc(&mut r) { self.gen_bt.push(0x5E1191); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E117E, 0x5E1191);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E11A3; continue; }
                pc = 0x5E1196;
                continue;
            }
            0x5E1196 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E11A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1032(&mut r) { self.gen_bt.push(0x5E11A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E117E, 0x5E11A0);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E11A3;
                continue;
            }
            0x5E11A3 => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5E11AF; continue; }
                pc = 0x5E11A8;
                continue;
            }
            0x5E11A8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E12E1;
                continue;
            }
            0x5E11AF => {
                edx = self.m.r32(edi.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(0x696C08);
                if fl_a != fl_b { pc = 0x5E11CA; continue; }
                pc = 0x5E11BE;
                continue;
            }
            0x5E11BE => {
                fl_a = edx; fl_b = self.m.r32(0x696C14);
                if fl_a == fl_b { pc = 0x5E12BC; continue; }
                pc = 0x5E11CA;
                continue;
            }
            0x5E11CA => {
                fl_a = self.m.r32(0x6B25F4); fl_b = esi;
                if fl_a == fl_b { pc = 0x5E128E; continue; }
                pc = 0x5E11D6;
                continue;
            }
            0x5E11D6 => {
                fl_a = (((self.m.r16(0x6B25E0) as u32)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                eax = (self.m.r16(0x6B25EE) as u32);
                ecx = (self.m.r16(0x6B25E8) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(0x6B25EC) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(0x6B25EA) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5E1213; continue; }
                pc = 0x5E11FE;
                continue;
            }
            0x5E11FE => {
                eax = (self.m.r16(0x6B25E4) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(0x6B25E6) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E121F;
                continue;
            }
            0x5E1213 => {
                eax = (self.m.r16(0x6B25E6) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E121F;
                continue;
            }
            0x5E121F => {
                eax = (self.m.r16(0x6B25E2) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E122C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0f89(&mut r) { self.gen_bt.push(0x5E122C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E117E, 0x5E122C);
                eax = (self.m.r16(0x6B259A) as u32);
                ecx = (self.m.r16(0x6B2594) as u32);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r16(0x6B258C) as u32)) & 0xFFFF); fl_b = (((esi & 0xFFFF)) & 0xFFFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(0x6B2598) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(0x6B2596) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x5E126E; continue; }
                pc = 0x5E1257;
                continue;
            }
            0x5E1257 => {
                eax = (self.m.r16(0x6B2590) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(0x6B2592) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E127C;
                continue;
            }
            0x5E126E => {
                eax = (self.m.r16(0x6B2592) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5E127C;
                continue;
            }
            0x5E127C => {
                eax = (self.m.r16(0x6B258E) as u32);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1289);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0f89(&mut r) { self.gen_bt.push(0x5E1289); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E117E, 0x5E1289);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                pc = 0x5E12BC;
                continue;
            }
            0x5E128E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E12A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0f89(&mut r) { self.gen_bt.push(0x5E12A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E117E, 0x5E12A2);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E12B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0f89(&mut r) { self.gen_bt.push(0x5E12B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E117E, 0x5E12B9);
                let addo = 0x48;
                esp = esp.wrapping_add(0x48);
                fl_a = esp; fl_b = addo;
                pc = 0x5E12BC;
                continue;
            }
            0x5E12BC => {
                ecx = self.m.r32(0x696C0C);
                eax = self.m.r32(0x696C18);
                fl_a = ecx; fl_b = eax;
                edx = self.m.r32(edi.wrapping_add(0x1C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5E12E4; continue; }
                pc = 0x5E12CE;
                continue;
            }
            0x5E12CE => {
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E12F4; continue; }
                pc = 0x5E12D2;
                continue;
            }
            0x5E12D2 => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E12F4; continue; }
                pc = 0x5E12D6;
                continue;
            }
            0x5E12D6 => {
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E12F8; continue; }
                pc = 0x5E12DA;
                continue;
            }
            0x5E12DA => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5E12F8; continue; }
                pc = 0x5E12DE;
                continue;
            }
            0x5E12DE => {
                eax = ebx;
                pc = 0x5E12E0;
                continue;
            }
            0x5E12E0 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E12E1;
                continue;
            }
            0x5E12E1 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp; ebp = self.m.r32(esp); esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E12E4 => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E12DE; continue; }
                pc = 0x5E12E8;
                continue;
            }
            0x5E12E8 => {
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E12DE; continue; }
                pc = 0x5E12EC;
                continue;
            }
            0x5E12EC => {
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5E12F8; continue; }
                pc = 0x5E12F0;
                continue;
            }
            0x5E12F0 => {
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5E12F8; continue; }
                pc = 0x5E12F4;
                continue;
            }
            0x5E12F4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E12E0;
                continue;
            }
            0x5E12F8 => {
                eax = self.m.r32(edi.wrapping_add(8));
                eax = eax.wrapping_mul(0x3C);
                let addo = self.m.r32(edi.wrapping_add(4));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(4)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x3C);
                let addo = self.m.r32(edi);
                eax = eax.wrapping_add(self.m.r32(edi));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x3E8);
                fl_a = edx; fl_b = ecx;
                if fl_a != fl_b { pc = 0x5E131D; continue; }
                pc = 0x5E1310;
                continue;
            }
            0x5E1310 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(0x696C10);
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                pc = 0x5E1328;
                continue;
            }
            0x5E131D => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(0x696C1C);
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                pc = 0x5E1328;
                continue;
            }
            0x5E1328 => {
                eax = ecx;
                pc = 0x5E12E0;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e132c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e132c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E132C, 0);
        let mut pc = 0x5E132Cu32;
        loop {
            match pc {
            0x5E132C => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681848; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1338);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E1338); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E132C, 0x5E1338);
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(0x6B25FC); fl_b = esi;
                if fl_a != fl_b { pc = 0x5E136C; continue; }
                pc = 0x5E1342;
                continue;
            }
            0x5E1342 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1349);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5E1349); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E132C, 0x5E1349);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (esi));
                fl_a = self.m.r32(0x6B25FC); fl_b = esi;
                if fl_a != fl_b { pc = 0x5E1360; continue; }
                pc = 0x5E1355;
                continue;
            }
            0x5E1355 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E135A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0c40(&mut r) { self.gen_bt.push(0x5E135A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E132C, 0x5E135A);
                { let v = (self.m.r32(0x6B25FC).wrapping_add(1)); self.m.w32(0x6B25FC, v); }
                fl_a = self.m.r32(0x6B25FC); fl_b = 0;
                pc = 0x5E1360;
                continue;
            }
            0x5E1360 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E136C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1372(&mut r) { self.gen_bt.push(0x5E136C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E132C, 0x5E136C);
                pc = 0x5E136C;
                continue;
            }
            0x5E136C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1371);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E1371); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E132C, 0x5E1371);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e1372 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e1372(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E1372, 0);
        let mut pc = 0x5E1372u32;
        loop {
            match pc {
            0x5E1372 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1379);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5E1379); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E1372, 0x5E1379);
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

    /// WA 0x5e137b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e137b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E137B, 0);
        let mut pc = 0x5E137Bu32;
        loop {
            match pc {
            0x5E137B => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681868; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1387);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E1387); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E137B, 0x5E1387);
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E138E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5E138E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E137B, 0x5E138E);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E139B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e117e(&mut r) { self.gen_bt.push(0x5E139B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E137B, 0x5E139B);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E13AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e13b3(&mut r) { self.gen_bt.push(0x5E13AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E137B, 0x5E13AA);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E13B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E13B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E137B, 0x5E13B2);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e13b3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e13b3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E13B3, 0);
        let mut pc = 0x5E13B3u32;
        loop {
            match pc {
            0x5E13B3 => {
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E13BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5E13BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E13B3, 0x5E13BA);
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

    /// WA 0x5e13bc (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e13bc(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E13BC, 0);
        let mut pc = 0x5E13BCu32;
        loop {
            match pc {
            0x5E13BC => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5E13E4; continue; }
                pc = 0x5E13C7;
                continue;
            }
            0x5E13C7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E13CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E13CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E13BC, 0x5E13CC);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E13DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E13DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E13BC, 0x5E13DC);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E13E4 => {
                ecx = self.m.r32(0x696C24);
                self.m.w32(eax, (ecx));
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5e13f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e13f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E13F0, 0);
        let mut pc = 0x5E13F0u32;
        loop {
            match pc {
            0x5E13F0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5E1418; continue; }
                pc = 0x5E13FB;
                continue;
            }
            0x5E13FB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1400);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E1400); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E13F0, 0x5E1400);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1410);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E1410); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E13F0, 0x5E1410);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E1418 => {
                ecx = self.m.r32(0x696C28);
                self.m.w32(eax, (ecx));
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5e1424 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e1424(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E1424, 0);
        let mut pc = 0x5E1424u32;
        loop {
            match pc {
            0x5E1424 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5E144C; continue; }
                pc = 0x5E142F;
                continue;
            }
            0x5E142F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1434);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E1434); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E1424, 0x5E1434);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E1444);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E1444); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E1424, 0x5E1444);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E144C => {
                ecx = self.m.r32(0x696C20);
                self.m.w32(eax, (ecx));
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5e1458 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e1458(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E1458, 0);
        let mut pc = 0x5E1458u32;
        loop {
            match pc {
            0x5E1458 => {
                eax = 0x696C24;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e145e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e145e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E145E, 0);
        let mut pc = 0x5E145Eu32;
        loop {
            match pc {
            0x5E145E => {
                eax = 0x696C28;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e1464 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e1464(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E1464, 0);
        let mut pc = 0x5E1464u32;
        loop {
            match pc {
            0x5E1464 => {
                eax = 0x696C20;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e146a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e146a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E146A, 0);
        let mut pc = 0x5E146Au32;
        loop {
            match pc {
            0x5E146A => {
                eax = 0x696CB0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e32ba (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e32ba(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E32BA, 0);
        let mut pc = 0x5E32BAu32;
        loop {
            match pc {
            0x5E32BA => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(0x6B2AA0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_sub(4), (eax));
                self.m.w32(ebp.wrapping_sub(0xC), (ebx));
                self.m.w32(ebp.wrapping_sub(8), (ebx));
                self.m.w32(ebp.wrapping_sub(0x10), (ebx));
                pc = 0x5E32DB;
                continue;
            }
            0x5E32DA => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E32DB;
                continue;
            }
            0x5E32DB => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a == fl_b { pc = 0x5E32DA; continue; }
                pc = 0x5E32E0;
                continue;
            }
            0x5E32E0 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x61) & 0xFF);
                if fl_a == fl_b { pc = 0x5E331F; continue; }
                pc = 0x5E32E6;
                continue;
            }
            0x5E32E6 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x72) & 0xFF);
                if fl_a == fl_b { pc = 0x5E3316; continue; }
                pc = 0x5E32EA;
                continue;
            }
            0x5E32EA => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x77) & 0xFF);
                if fl_a == fl_b { pc = 0x5E330D; continue; }
                pc = 0x5E32EE;
                continue;
            }
            0x5E32EE => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E32F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E32F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E32F3);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3303);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E3303); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E3303);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E3556;
                continue;
            }
            0x5E330D => {
                self.m.w32(ebp.wrapping_add(0xC), (0x301));
                pc = 0x5E3326;
                continue;
            }
            0x5E3316 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 1); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (ebx));
                pc = 0x5E332A;
                continue;
            }
            0x5E331F => {
                self.m.w32(ebp.wrapping_add(0xC), (0x109));
                pc = 0x5E3326;
                continue;
            }
            0x5E3326 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 2); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5E332A;
                continue;
            }
            0x5E332A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5E34F0; continue; }
                pc = 0x5E3339;
                continue;
            }
            0x5E3339 => {
                edx = ecx.wrapping_add(0x7F);
                edi = 0x4000;
                pc = 0x5E3341;
                continue;
            }
            0x5E3341 => {
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E3474; continue; }
                pc = 0x5E3349;
                continue;
            }
            0x5E3349 => {
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = 0x53;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E33F7; continue; }
                pc = 0x5E3355;
                continue;
            }
            0x5E3355 => {
                if fl_a == fl_b { pc = 0x5E33E5; continue; }
                pc = 0x5E335B;
                continue;
            }
            0x5E335B => {
                fl_a = eax; fl_b = 0x20;
                eax = eax.wrapping_sub(0x20);
                if fl_a == fl_b { pc = 0x5E3469; continue; }
                pc = 0x5E3364;
                continue;
            }
            0x5E3364 => {
                fl_a = eax; fl_b = 0xB;
                eax = eax.wrapping_sub(0xB);
                if fl_a == fl_b { pc = 0x5E33BF; continue; }
                pc = 0x5E3369;
                continue;
            }
            0x5E3369 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E33B3; continue; }
                pc = 0x5E336C;
                continue;
            }
            0x5E336C => {
                fl_a = eax; fl_b = 0x18;
                eax = eax.wrapping_sub(0x18);
                if fl_a == fl_b { pc = 0x5E33A0; continue; }
                pc = 0x5E3371;
                continue;
            }
            0x5E3371 => {
                fl_a = eax; fl_b = 0xA;
                eax = eax.wrapping_sub(0xA);
                if fl_a == fl_b { pc = 0x5E3398; continue; }
                pc = 0x5E3376;
                continue;
            }
            0x5E3376 => {
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                if fl_a != fl_b { pc = 0x5E34F9; continue; }
                pc = 0x5E337F;
                continue;
            }
            0x5E337F => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E345E; continue; }
                pc = 0x5E3388;
                continue;
            }
            0x5E3388 => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 0x10); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5E3469;
                continue;
            }
            0x5E3398 => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | edx); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E3469;
                continue;
            }
            0x5E33A0 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xC)) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E345E; continue; }
                pc = 0x5E33AA;
                continue;
            }
            0x5E33AA => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 0x40); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E3469;
                continue;
            }
            0x5E33B3 => {
                self.m.w32(ebp.wrapping_sub(0x10), (1));
                pc = 0x5E345E;
                continue;
            }
            0x5E33BF => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xC)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E345E; continue; }
                pc = 0x5E33C9;
                continue;
            }
            0x5E33C9 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                eax = eax & 0xFFFFFFFE;
                fl_a = eax; fl_b = 0;
                eax = eax | 2;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xC), (eax));
                eax = self.m.r32(ebp.wrapping_sub(4));
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                eax = eax | edx;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x5E3469;
                continue;
            }
            0x5E33E5 => {
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E345E; continue; }
                pc = 0x5E33EA;
                continue;
            }
            0x5E33EA => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 0x20); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(8), (1));
                pc = 0x5E3469;
                continue;
            }
            0x5E33F7 => {
                fl_a = eax; fl_b = 0x54;
                eax = eax.wrapping_sub(0x54);
                if fl_a == fl_b { pc = 0x5E3456; continue; }
                pc = 0x5E33FC;
                continue;
            }
            0x5E33FC => {
                fl_a = eax; fl_b = 0xE;
                eax = eax.wrapping_sub(0xE);
                if fl_a == fl_b { pc = 0x5E3445; continue; }
                pc = 0x5E3401;
                continue;
            }
            0x5E3401 => {
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3434; continue; }
                pc = 0x5E3404;
                continue;
            }
            0x5E3404 => {
                fl_a = eax; fl_b = 0xB;
                eax = eax.wrapping_sub(0xB);
                if fl_a == fl_b { pc = 0x5E341F; continue; }
                pc = 0x5E3409;
                continue;
            }
            0x5E3409 => {
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                if fl_a != fl_b { pc = 0x5E34F9; continue; }
                pc = 0x5E3412;
                continue;
            }
            0x5E3412 => {
                fl_a = (((self.m.r16(ebp.wrapping_add(0xC)) as u32) & 0xC000) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E345E; continue; }
                pc = 0x5E341A;
                continue;
            }
            0x5E341A => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | edi); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E3469;
                continue;
            }
            0x5E341F => {
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E345E; continue; }
                pc = 0x5E3424;
                continue;
            }
            0x5E3424 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0xFFFFBFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0xC), (1));
                pc = 0x5E3469;
                continue;
            }
            0x5E3434 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5E345E; continue; }
                pc = 0x5E3439;
                continue;
            }
            0x5E3439 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | edi); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0xC), (1));
                pc = 0x5E3469;
                continue;
            }
            0x5E3445 => {
                fl_a = (((self.m.r16(ebp.wrapping_add(0xC)) as u32) & 0xC000) & 0xFFFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E345E; continue; }
                pc = 0x5E344D;
                continue;
            }
            0x5E344D => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 0x8000); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E3469;
                continue;
            }
            0x5E3456 => {
                fl_a = (((self.m.r16(ebp.wrapping_add(0xC)) as u32) & 0x1000) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E3462; continue; }
                pc = 0x5E345E;
                continue;
            }
            0x5E345E => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E3469;
                continue;
            }
            0x5E3462 => {
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 0x1000); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E3469;
                continue;
            }
            0x5E3469 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x5E3341; continue; }
                pc = 0x5E3474;
                continue;
            }
            0x5E3474 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x10)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E34F0; continue; }
                pc = 0x5E3479;
                continue;
            }
            0x5E3479 => {
                pc = 0x5E347C;
                continue;
            }
            0x5E347B => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E347C;
                continue;
            }
            0x5E347C => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a == fl_b { pc = 0x5E347B; continue; }
                pc = 0x5E3481;
                continue;
            }
            0x5E3481 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61F5CC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E348E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db1ee(&mut r) { self.gen_bt.push(0x5E348E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E348E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E34F9; continue; }
                pc = 0x5E3495;
                continue;
            }
            0x5E3495 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                { let v = 0x61F5D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E34A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1a9f(&mut r) { self.gen_bt.push(0x5E34A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E34A3);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5E34B5; continue; }
                pc = 0x5E34A9;
                continue;
            }
            0x5E34A9 => {
                let addo = 5;
                esi = esi.wrapping_add(5);
                fl_a = esi; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 0x40000); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E34F0;
                continue;
            }
            0x5E34B5 => {
                { let v = 0x61F5DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E34C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1a9f(&mut r) { self.gen_bt.push(0x5E34C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E34C0);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5E34D2; continue; }
                pc = 0x5E34C6;
                continue;
            }
            0x5E34C6 => {
                let addo = 8;
                esi = esi.wrapping_add(8);
                fl_a = esi; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 0x20000); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E34F0;
                continue;
            }
            0x5E34D2 => {
                { let v = 0x61F5E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E34DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1a9f(&mut r) { self.gen_bt.push(0x5E34DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E34DD);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5E34F9; continue; }
                pc = 0x5E34E3;
                continue;
            }
            0x5E34E3 => {
                let addo = 7;
                esi = esi.wrapping_add(7);
                fl_a = esi; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_add(0xC)) | 0x10000); self.m.w32(ebp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                pc = 0x5E34F0;
                continue;
            }
            0x5E34EF => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E34F0;
                continue;
            }
            0x5E34F0 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a == fl_b { pc = 0x5E34EF; continue; }
                pc = 0x5E34F5;
                continue;
            }
            0x5E34F5 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x5E3513; continue; }
                pc = 0x5E34F9;
                continue;
            }
            0x5E34F9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E34FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E34FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E34FE);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E350E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E350E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E350E);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E3531;
                continue;
            }
            0x5E3513 => {
                { let v = 0x180; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x10);
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E352A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e5f4a(&mut r) { self.gen_bt.push(0x5E352A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E32BA, 0x5E352A);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3535; continue; }
                pc = 0x5E3531;
                continue;
            }
            0x5E3531 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E3555;
                continue;
            }
            0x5E3535 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = (self.m.r32(0x6B2020).wrapping_add(1)); self.m.w32(0x6B2020, v); }
                fl_a = self.m.r32(0x6B2020); fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax, (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0x1C), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                pc = 0x5E3555;
                continue;
            }
            0x5E3555 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E3556;
                continue;
            }
            0x5E3556 => {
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

    /// WA 0x5e355a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e355a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E355A, 0);
        let mut pc = 0x5E355Au32;
        loop {
            match pc {
            0x5E355A => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x681888; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3566);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E3566); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E3566);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3574);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db946(&mut r) { self.gen_bt.push(0x5E3574); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E3574);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E357A;
                continue;
            }
            0x5E357A => {
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                fl_a = esi; fl_b = self.m.r32(0x8C4140);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5E3650; continue; }
                pc = 0x5E3589;
                continue;
            }
            0x5E3589 => {
                eax = self.m.r32(0x8C3130);
                eax = eax.wrapping_add(esi.wrapping_mul(4));
                fl_a = self.m.r32(eax); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E35EB; continue; }
                pc = 0x5E3595;
                continue;
            }
            0x5E3595 => {
                eax = self.m.r32(eax);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = (((eax & 0xFF) & 0x83) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E35E4; continue; }
                pc = 0x5E359E;
                continue;
            }
            0x5E359E => {
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) < 0 { pc = 0x5E35E4; continue; }
                pc = 0x5E35A3;
                continue;
            }
            0x5E35A3 => {
                eax = esi.wrapping_sub(3);
                fl_a = eax; fl_b = 0x10;
                if fl_a > fl_b { pc = 0x5E35BD; continue; }
                pc = 0x5E35AB;
                continue;
            }
            0x5E35AB => {
                eax = esi.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E35B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db883(&mut r) { self.gen_bt.push(0x5E35B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E35B4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3650; continue; }
                pc = 0x5E35BD;
                continue;
            }
            0x5E35BD => {
                eax = self.m.r32(0x8C3130);
                { let v = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E35CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4f53(&mut r) { self.gen_bt.push(0x5E35CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E35CB);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = self.m.r32(0x8C3130);
                eax = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)));
                fl_a = (((self.m.r8(eax.wrapping_add(0xC)) as u32) & 0x83) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E35E7; continue; }
                pc = 0x5E35DB;
                continue;
            }
            0x5E35DB => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E35E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4fb7(&mut r) { self.gen_bt.push(0x5E35E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E35E2);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E35E4;
                continue;
            }
            0x5E35E4 => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E357A;
                continue;
            }
            0x5E35E7 => {
                edi = eax;
                pc = 0x5E364D;
                continue;
            }
            0x5E35EB => {
                fl_c = ((esi as u64) >> (32 - 2)) as u32 & 1;
                esi = esi.wrapping_shl(2 & 31);
                fl_a = esi; fl_b = 0;
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E35F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e032d(&mut r) { self.gen_bt.push(0x5E35F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E35F5);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(0x8C3130);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)), (eax));
                eax = self.m.r32(0x8C3130);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E3650; continue; }
                pc = 0x5E360A;
                continue;
            }
            0x5E360A => {
                { let v = 0xFA0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(eax);
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E361A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e0b7b(&mut r) { self.gen_bt.push(0x5E361A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E361A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax & eax; fl_b = 0;
                eax = self.m.r32(0x8C3130);
                if fl_a != 0 { pc = 0x5E3638; continue; }
                pc = 0x5E3625;
                continue;
            }
            0x5E3625 => {
                { let v = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E362D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x5E362D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E362D);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = self.m.r32(0x8C3130);
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(1)), (ebx));
                pc = 0x5E3650;
                continue;
            }
            0x5E3638 => {
                eax = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)));
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A1D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3645);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3645); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E3645);
                eax = self.m.r32(0x8C3130);
                edi = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)));
                pc = 0x5E364D;
                continue;
            }
            0x5E364D => {
                self.m.w32(ebp.wrapping_sub(0x1C), (edi));
                pc = 0x5E3650;
                continue;
            }
            0x5E3650 => {
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5E366A; continue; }
                pc = 0x5E3654;
                continue;
            }
            0x5E3654 => {
                { let v = (self.m.r32(edi.wrapping_add(0xC)) & 0x8000); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                self.m.w32(edi.wrapping_add(4), (ebx));
                self.m.w32(edi.wrapping_add(8), (ebx));
                self.m.w32(edi, (ebx));
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                { let v = (self.m.r32(edi.wrapping_add(0x10)) | 0xFFFFFFFF); self.m.w32(edi.wrapping_add(0x10), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x10)); fl_b = 0;
                pc = 0x5E366A;
                continue;
            }
            0x5E366A => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3676);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3681(&mut r) { self.gen_bt.push(0x5E3676); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E3676);
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E367D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E367D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E355A, 0x5E367D);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e3681 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e3681(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E3681, 0);
        let mut pc = 0x5E3681u32;
        loop {
            match pc {
            0x5E3681 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3688);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db86e(&mut r) { self.gen_bt.push(0x5E3688); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3681, 0x5E3688);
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

    /// WA 0x5e377e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e377e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E377E, 0);
        let mut pc = 0x5E377Eu32;
        loop {
            match pc {
            0x5E377E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = edx;
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3790);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3790); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E377E, 0x5E3790);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5e37ae (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e37ae(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E37AE, 0);
        let mut pc = 0x5E37AEu32;
        loop {
            match pc {
            0x5E37AE => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5E37C3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E37C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5effc8(&mut r) { self.gen_bt.push(0x5E37C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37AE, 0x5E37C3);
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

    /// WA 0x5e37c3 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e37c3(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E37C3, 0);
        let mut pc = 0x5E37C3u32;
        loop {
            match pc {
            0x5E37C3 => {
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

    /// WA 0x5e37c8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e37c8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E37C8, 0);
        let mut pc = 0x5E37C8u32;
        loop {
            match pc {
            0x5E37C8 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E37D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e368c(&mut r) { self.gen_bt.push(0x5E37D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37C8, 0x5E37D8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e37df (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e37df(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E37DF, 0);
        let mut pc = 0x5E37DFu32;
        loop {
            match pc {
            0x5E37DF => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp.wrapping_sub(0x518);
                fl_a = esp; fl_b = 0x594;
                esp = esp.wrapping_sub(0x594);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x514), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x524));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x528)); fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x64), (eax));
                self.m.w32(ebp.wrapping_sub(0x60), (esi));
                self.m.w32(ebp.wrapping_sub(0x68), (esi));
                if fl_a != fl_b { pc = 0x5E381B; continue; }
                pc = 0x5E3814;
                continue;
            }
            0x5E3814 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E3D8F;
                continue;
            }
            0x5E381B => {
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x5E3846; continue; }
                pc = 0x5E381F;
                continue;
            }
            0x5E381F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3824);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E3824); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3824);
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E382B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E382B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E382B);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E383B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E383B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E383B);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E3D8F;
                continue;
            }
            0x5E3846 => {
                esi = self.m.r32(ebp.wrapping_add(0x520));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi;
                ebx = ebx & 0x1F;
                fl_a = ebx; fl_b = 0;
                ebx = ebx.wrapping_mul(0x38);
                eax = esi;
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_mul(4).wrapping_add(0x8C3000);
                eax = self.m.r32(edi);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x24)) as u32)) & 0xFF);
                let addo = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add((ecx & 0xFF))) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                fl_c = ((((ecx & 0xFF) as u8 as i8 as i32) >> (1 - 1)) as u32) & 1;
                ecx = (ecx & !0xFF) | ((((((ecx & 0xFF) as u8 as i8 as i32) >> (1 & 31)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x70), (edi));
                self.m.w8(ebp.wrapping_sub(0x55), ((ecx & 0xFF)) as u8);
                if fl_a == fl_b { pc = 0x5E387D; continue; }
                pc = 0x5E3878;
                continue;
            }
            0x5E3878 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a != fl_b { pc = 0x5E38B0; continue; }
                pc = 0x5E387D;
                continue;
            }
            0x5E387D => {
                ecx = self.m.r32(ebp.wrapping_add(0x528));
                ecx = !ecx;
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E38B0; continue; }
                pc = 0x5E388A;
                continue;
            }
            0x5E388A => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E388F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E388F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E388F);
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3898);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E3898); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3898);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x16));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E38A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E38A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E38A8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E3D85;
                continue;
            }
            0x5E38B0 => {
                fl_a = (((self.m.r8(eax.wrapping_add(4)) as u32) & 0x20) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E38C5; continue; }
                pc = 0x5E38B6;
                continue;
            }
            0x5E38B6 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E38C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e53b4(&mut r) { self.gen_bt.push(0x5E38C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E38C2);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x5E38C5;
                continue;
            }
            0x5E38C5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E38CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ea7a9(&mut r) { self.gen_bt.push(0x5E38CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E38CB);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5E3ACA; continue; }
                pc = 0x5E38D4;
                continue;
            }
            0x5E38D4 => {
                eax = self.m.r32(edi);
                fl_a = (((self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E3ACA; continue; }
                pc = 0x5E38E1;
                continue;
            }
            0x5E38E1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E38E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dcd75(&mut r) { self.gen_bt.push(0x5E38E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E38E6);
                eax = self.m.r32(eax.wrapping_add(0x6C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x14)); fl_b = ecx;
                eax = ebp.wrapping_sub(0x7C);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                let tgt = self.m.r32(0x61A27C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3902);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3902); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3902);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3ACA; continue; }
                pc = 0x5E390A;
                continue;
            }
            0x5E390A => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3918; continue; }
                pc = 0x5E390E;
                continue;
            }
            0x5E390E => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x55)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5E3ACA; continue; }
                pc = 0x5E3918;
                continue;
            }
            0x5E3918 => {
                let tgt = self.m.r32(0x61A278);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E391E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E391E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E391E);
                { let v = (self.m.r32(ebp.wrapping_sub(0x50)) & 0); self.m.w32(ebp.wrapping_sub(0x50), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x528)); fl_b = 0;
                esi = self.m.r32(ebp.wrapping_sub(0x64));
                self.m.w32(ebp.wrapping_sub(0x7C), (eax));
                self.m.w32(ebp.wrapping_sub(0x74), (esi));
                if fl_a <= fl_b { pc = 0x5E3D37; continue; }
                pc = 0x5E3938;
                continue;
            }
            0x5E3938 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)) & 0); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = 0;
                pc = 0x5E3941;
                continue;
            }
            0x5E393E => {
                esi = self.m.r32(ebp.wrapping_sub(0x74));
                pc = 0x5E3941;
                continue;
            }
            0x5E3941 => {
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_sub(0x55)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5E3A52; continue; }
                pc = 0x5E394C;
                continue;
            }
            0x5E394C => {
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                eax = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x78), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3961);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e55a0(&mut r) { self.gen_bt.push(0x5E3961); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3961);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5E3980; continue; }
                pc = 0x5E3966;
                continue;
            }
            0x5E3966 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x54);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3972);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec6f4(&mut r) { self.gen_bt.push(0x5E3972); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3972);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5E3D2D; continue; }
                pc = 0x5E397E;
                continue;
            }
            0x5E397E => {
                pc = 0x5E39B0;
                continue;
            }
            0x5E3980 => {
                eax = self.m.r32(ebp.wrapping_sub(0x64));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                let addo = self.m.r32(ebp.wrapping_add(0x528));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(0x528)));
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a <= fl_b { pc = 0x5E3D2D; continue; }
                pc = 0x5E3994;
                continue;
            }
            0x5E3994 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x54);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E39A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec6f4(&mut r) { self.gen_bt.push(0x5E39A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E39A0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5E3D2D; continue; }
                pc = 0x5E39AC;
                continue;
            }
            0x5E39AC => {
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = 0;
                pc = 0x5E39B0;
                continue;
            }
            0x5E39B0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x50C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x54);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x7C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x74), (esi));
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E39D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E39D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E39D4);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3D2D; continue; }
                pc = 0x5E39DE;
                continue;
            }
            0x5E39DE => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x50);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x50C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A374);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E39F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E39F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E39F7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3D24; continue; }
                pc = 0x5E39FF;
                continue;
            }
            0x5E39FF => {
                eax = self.m.r32(ebp.wrapping_sub(0x50));
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_sub(0x60)).wrapping_add(eax)); self.m.w32(ebp.wrapping_sub(0x60), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x60)); fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E3D2D; continue; }
                pc = 0x5E3A0D;
                continue;
            }
            0x5E3A0D => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x78)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E3AB6; continue; }
                pc = 0x5E3A17;
                continue;
            }
            0x5E3A17 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x50);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x50C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                self.m.w8(ebp.wrapping_add(0x50C), (0xD) as u8);
                { let v = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A374);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3A38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3A38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3A38);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3D24; continue; }
                pc = 0x5E3A40;
                continue;
            }
            0x5E3A40 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E3D2D; continue; }
                pc = 0x5E3A4A;
                continue;
            }
            0x5E3A4A => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x68)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x68), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x68)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x60)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x60), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x60)); fl_b = 0;
                pc = 0x5E3AB6;
                continue;
            }
            0x5E3A52 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a == fl_b { pc = 0x5E3A5A; continue; }
                pc = 0x5E3A56;
                continue;
            }
            0x5E3A56 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a != fl_b { pc = 0x5E3A75; continue; }
                pc = 0x5E3A5A;
                continue;
            }
            0x5E3A5A => {
                ecx = (self.m.r16(esi) as u32);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((ecx & 0xFFFF)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                let addo = 2;
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)).wrapping_add(2)); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x54), (ecx));
                self.m.w32(ebp.wrapping_sub(0x74), (esi));
                self.m.w32(ebp.wrapping_sub(0x78), (edx));
                pc = 0x5E3A75;
                continue;
            }
            0x5E3A75 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a == fl_b { pc = 0x5E3A7D; continue; }
                pc = 0x5E3A79;
                continue;
            }
            0x5E3A79 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a != fl_b { pc = 0x5E3AB6; continue; }
                pc = 0x5E3A7D;
                continue;
            }
            0x5E3A7D => {
                { let v = self.m.r32(ebp.wrapping_sub(0x54)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3A85);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec70b(&mut r) { self.gen_bt.push(0x5E3A85); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3A85);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(ebp.wrapping_sub(0x54)) as u32)) & 0xFFFF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5E3D24; continue; }
                pc = 0x5E3A90;
                continue;
            }
            0x5E3A90 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x60)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x60), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x60)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x78)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5E3AB6; continue; }
                pc = 0x5E3A99;
                continue;
            }
            0x5E3A99 => {
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x54), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3AA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ec70b(&mut r) { self.gen_bt.push(0x5E3AA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3AA5);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(ebp.wrapping_sub(0x54)) as u32)) & 0xFFFF);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5E3D24; continue; }
                pc = 0x5E3AB0;
                continue;
            }
            0x5E3AB0 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x60)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x60), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x60)); fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x68)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x68), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x68)); fl_b = 0;
                pc = 0x5E3AB6;
                continue;
            }
            0x5E3AB6 => {
                eax = self.m.r32(ebp.wrapping_add(0x528));
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = eax;
                if fl_a < fl_b { pc = 0x5E393E; continue; }
                pc = 0x5E3AC5;
                continue;
            }
            0x5E3AC5 => {
                pc = 0x5E3D2D;
                continue;
            }
            0x5E3ACA => {
                eax = self.m.r32(edi);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax.wrapping_add(4)) as u32) & 0x80) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E3CFD; continue; }
                pc = 0x5E3AD8;
                continue;
            }
            0x5E3AD8 => {
                eax = self.m.r32(ebp.wrapping_sub(0x64));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x55)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(ebp.wrapping_sub(0x54), (esi));
                if fl_a != fl_b { pc = 0x5E3B7B; continue; }
                pc = 0x5E3AEA;
                continue;
            }
            0x5E3AEA => {
                fl_a = self.m.r32(ebp.wrapping_add(0x528)); fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x50), (eax));
                if fl_a <= fl_b { pc = 0x5E3D5E; continue; }
                pc = 0x5E3AF9;
                continue;
            }
            0x5E3AF9 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x50));
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)) & 0); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_sub(0x64));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x64)));
                eax = ebp.wrapping_sub(0x4C);
                pc = 0x5E3B06;
                continue;
            }
            0x5E3B06 => {
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x528));
                if fl_a >= fl_b { pc = 0x5E3B35; continue; }
                pc = 0x5E3B0E;
                continue;
            }
            0x5E3B0E => {
                edx = self.m.r32(ebp.wrapping_sub(0x50));
                { let v = (self.m.r32(ebp.wrapping_sub(0x50)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x50), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = 0;
                edx = (edx & !0xFF) | (((self.m.r8(edx) as u32)) & 0xFF);
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((0xA) & 0xFF);
                if fl_a != fl_b { pc = 0x5E3B26; continue; }
                pc = 0x5E3B1C;
                continue;
            }
            0x5E3B1C => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x68)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x68), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x68)); fl_b = 0;
                self.m.w8(eax, (0xD) as u8);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = 0;
                pc = 0x5E3B26;
                continue;
            }
            0x5E3B26 => {
                self.m.w8(eax, ((edx & 0xFF)) as u8);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = 0x400;
                if fl_a < fl_b { pc = 0x5E3B06; continue; }
                pc = 0x5E3B35;
                continue;
            }
            0x5E3B35 => {
                esi = eax;
                eax = ebp.wrapping_sub(0x4C);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x6C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x4C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A374);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3B52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3B52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3B52);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3D24; continue; }
                pc = 0x5E3B5A;
                continue;
            }
            0x5E3B5A => {
                eax = self.m.r32(ebp.wrapping_sub(0x6C));
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_sub(0x60)).wrapping_add(eax)); self.m.w32(ebp.wrapping_sub(0x60), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x60)); fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E3D2D; continue; }
                pc = 0x5E3B68;
                continue;
            }
            0x5E3B68 => {
                eax = self.m.r32(ebp.wrapping_sub(0x50));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x64));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x64)));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x528));
                if fl_a < fl_b { pc = 0x5E3AF9; continue; }
                pc = 0x5E3B76;
                continue;
            }
            0x5E3B76 => {
                pc = 0x5E3D2D;
                continue;
            }
            0x5E3B7B => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(0x55)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a != fl_b { pc = 0x5E3C22; continue; }
                pc = 0x5E3B85;
                continue;
            }
            0x5E3B85 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x528)); fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x50), (eax));
                if fl_a <= fl_b { pc = 0x5E3D5E; continue; }
                pc = 0x5E3B94;
                continue;
            }
            0x5E3B94 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x50));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_sub(0x64));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x64)));
                eax = ebp.wrapping_sub(0x4C);
                pc = 0x5E3B9F;
                continue;
            }
            0x5E3B9F => {
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x528));
                if fl_a >= fl_b { pc = 0x5E3BD8; continue; }
                pc = 0x5E3BA7;
                continue;
            }
            0x5E3BA7 => {
                edx = self.m.r32(ebp.wrapping_sub(0x50));
                let addo = 2;
                { let v = (self.m.r32(ebp.wrapping_sub(0x50)).wrapping_add(2)); self.m.w32(ebp.wrapping_sub(0x50), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = addo;
                edx = (self.m.r16(edx) as u32);
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = 0;
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5E3BC6; continue; }
                pc = 0x5E3BB9;
                continue;
            }
            0x5E3BB9 => {
                let addo = 2;
                { let v = (self.m.r32(ebp.wrapping_sub(0x68)).wrapping_add(2)); self.m.w32(ebp.wrapping_sub(0x68), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x68)); fl_b = addo;
                self.m.w16(eax, (0xD) as u16);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                pc = 0x5E3BC6;
                continue;
            }
            0x5E3BC6 => {
                edi = self.m.r32(ebp.wrapping_sub(0x70));
                self.m.w16(eax, ((edx & 0xFFFF)) as u16);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0x3FF;
                if fl_a < fl_b { pc = 0x5E3B9F; continue; }
                pc = 0x5E3BD8;
                continue;
            }
            0x5E3BD8 => {
                esi = eax;
                eax = ebp.wrapping_sub(0x4C);
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x6C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x4C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi);
                { let v = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A374);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3BF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3BF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3BF5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3D24; continue; }
                pc = 0x5E3BFD;
                continue;
            }
            0x5E3BFD => {
                eax = self.m.r32(ebp.wrapping_sub(0x6C));
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_sub(0x60)).wrapping_add(eax)); self.m.w32(ebp.wrapping_sub(0x60), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x60)); fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E3D2D; continue; }
                pc = 0x5E3C0B;
                continue;
            }
            0x5E3C0B => {
                eax = self.m.r32(ebp.wrapping_sub(0x50));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x64));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x64)));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x528));
                if fl_a < fl_b { pc = 0x5E3B94; continue; }
                pc = 0x5E3C1D;
                continue;
            }
            0x5E3C1D => {
                pc = 0x5E3D2D;
                continue;
            }
            0x5E3C22 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x528)); fl_b = esi;
                self.m.w32(ebp.wrapping_sub(0x5C), (eax));
                if fl_a <= fl_b { pc = 0x5E3D5E; continue; }
                pc = 0x5E3C31;
                continue;
            }
            0x5E3C31 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x5C));
                { let v = (self.m.r32(ebp.wrapping_sub(0x50)) & 0); self.m.w32(ebp.wrapping_sub(0x50), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_sub(0x64));
                ecx = ecx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x64)));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x3B8);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E3C44;
                continue;
            }
            0x5E3C44 => {
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x528));
                if fl_a >= fl_b { pc = 0x5E3C78; continue; }
                pc = 0x5E3C4C;
                continue;
            }
            0x5E3C4C => {
                edx = self.m.r32(ebp.wrapping_sub(0x5C));
                edx = (self.m.r16(edx) as u32);
                let addo = esi;
                { let v = (self.m.r32(ebp.wrapping_sub(0x5C)).wrapping_add(esi)); self.m.w32(ebp.wrapping_sub(0x5C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x5C)); fl_b = addo;
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFFFF)) & 0xFFFF); fl_b = ((0xA) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5E3C67; continue; }
                pc = 0x5E3C5D;
                continue;
            }
            0x5E3C5D => {
                self.m.w16(eax, (0xD) as u16);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(ebp.wrapping_sub(0x50)).wrapping_add(esi)); self.m.w32(ebp.wrapping_sub(0x50), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = addo;
                pc = 0x5E3C67;
                continue;
            }
            0x5E3C67 => {
                let addo = esi;
                { let v = (self.m.r32(ebp.wrapping_sub(0x50)).wrapping_add(esi)); self.m.w32(ebp.wrapping_sub(0x50), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = addo;
                self.m.w16(eax, ((edx & 0xFFFF)) as u16);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_sub(0x50)); fl_b = 0x152;
                if fl_a < fl_b { pc = 0x5E3C44; continue; }
                pc = 0x5E3C78;
                continue;
            }
            0x5E3C78 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2AB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x108);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x3B8);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFDE9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3D8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3CA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3CA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3CA5);
                edi = eax;
                fl_a = edi; fl_b = esi;
                if fl_a == fl_b { pc = 0x5E3D24; continue; }
                pc = 0x5E3CAB;
                continue;
            }
            0x5E3CAB => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x6C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x108);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(0x70));
                eax = self.m.r32(eax);
                { let v = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(1))); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A374);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3CCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3CCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3CCC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3CD9; continue; }
                pc = 0x5E3CD0;
                continue;
            }
            0x5E3CD0 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x6C));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(0x6C)));
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E3CAB; continue; }
                pc = 0x5E3CD7;
                continue;
            }
            0x5E3CD7 => {
                pc = 0x5E3CE2;
                continue;
            }
            0x5E3CD9 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3CDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3CDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3CDF);
                self.m.w32(ebp.wrapping_sub(0x54), (eax));
                pc = 0x5E3CE2;
                continue;
            }
            0x5E3CE2 => {
                fl_a = edi; fl_b = esi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5E3D2D; continue; }
                pc = 0x5E3CE6;
                continue;
            }
            0x5E3CE6 => {
                eax = self.m.r32(ebp.wrapping_sub(0x5C));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x64));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x64)));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x528));
                self.m.w32(ebp.wrapping_sub(0x60), (eax));
                if fl_a < fl_b { pc = 0x5E3C31; continue; }
                pc = 0x5E3CFB;
                continue;
            }
            0x5E3CFB => {
                pc = 0x5E3D2D;
                continue;
            }
            0x5E3CFD => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x6C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x528)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x64)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(eax); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A374);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3D14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3D14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3D14);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3D24; continue; }
                pc = 0x5E3D18;
                continue;
            }
            0x5E3D18 => {
                eax = self.m.r32(ebp.wrapping_sub(0x6C));
                { let v = (self.m.r32(ebp.wrapping_sub(0x54)) & 0); self.m.w32(ebp.wrapping_sub(0x54), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x54)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x60), (eax));
                pc = 0x5E3D2D;
                continue;
            }
            0x5E3D24 => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3D2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3D2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3D2A);
                self.m.w32(ebp.wrapping_sub(0x54), (eax));
                pc = 0x5E3D2D;
                continue;
            }
            0x5E3D2D => {
                eax = self.m.r32(ebp.wrapping_sub(0x60));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5E3D8A; continue; }
                pc = 0x5E3D34;
                continue;
            }
            0x5E3D34 => {
                edi = self.m.r32(ebp.wrapping_sub(0x70));
                pc = 0x5E3D37;
                continue;
            }
            0x5E3D37 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x54)); fl_b = esi;
                if fl_a == fl_b { pc = 0x5E3D5E; continue; }
                pc = 0x5E3D3E;
                continue;
            }
            0x5E3D3E => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = self.m.r32(ebp.wrapping_sub(0x54)); fl_b = esi;
                if fl_a != fl_b { pc = 0x5E3D53; continue; }
                pc = 0x5E3D46;
                continue;
            }
            0x5E3D46 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3D4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E3D4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3D4B);
                self.m.w32(eax, (9));
                pc = 0x5E3D7E;
                continue;
            }
            0x5E3D53 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x54)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3D5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b45(&mut r) { self.gen_bt.push(0x5E3D5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3D5B);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E3D85;
                continue;
            }
            0x5E3D5E => {
                eax = self.m.r32(edi);
                fl_a = (((self.m.r8(ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4)) as u32) & 0x40) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E3D73; continue; }
                pc = 0x5E3D67;
                continue;
            }
            0x5E3D67 => {
                eax = self.m.r32(ebp.wrapping_sub(0x64));
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0x1A) & 0xFF);
                if fl_a != fl_b { pc = 0x5E3D73; continue; }
                pc = 0x5E3D6F;
                continue;
            }
            0x5E3D6F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E3D8D;
                continue;
            }
            0x5E3D73 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3D78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E3D78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3D78);
                self.m.w32(eax, (0x1C));
                pc = 0x5E3D7E;
                continue;
            }
            0x5E3D7E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3D83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E3D83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3D83);
                self.m.w32(eax, (esi));
                pc = 0x5E3D85;
                continue;
            }
            0x5E3D85 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E3D8D;
                continue;
            }
            0x5E3D8A => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_sub(0x68));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x68)));
                pc = 0x5E3D8D;
                continue;
            }
            0x5E3D8D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5E3D8F;
                continue;
            }
            0x5E3D8F => {
                ecx = self.m.r32(ebp.wrapping_add(0x514));
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3D9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5E3D9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E37DF, 0x5E3D9D);
                let addo = 0x518;
                ebp = ebp.wrapping_add(0x518);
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

    /// WA 0x5e3da5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e3da5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E3DA5, 0);
        let mut pc = 0x5E3DA5u32;
        loop {
            match pc {
            0x5E3DA5 => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6818A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3DB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99ac(&mut r) { self.gen_bt.push(0x5E3DB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3DB1);
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x5E3DD4; continue; }
                pc = 0x5E3DB9;
                continue;
            }
            0x5E3DB9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3DBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E3DBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3DBE);
                { let v = (self.m.r32(eax) & 0); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3DC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E3DC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3DC6);
                self.m.w32(eax, (9));
                pc = 0x5E3DCC;
                continue;
            }
            0x5E3DCC => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E3E71;
                continue;
            }
            0x5E3DD4 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5E3DE2; continue; }
                pc = 0x5E3DDA;
                continue;
            }
            0x5E3DDA => {
                fl_a = eax; fl_b = self.m.r32(0x8C2FFC);
                if fl_a < fl_b { pc = 0x5E3E03; continue; }
                pc = 0x5E3DE2;
                continue;
            }
            0x5E3DE2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3DE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E3DE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3DE7);
                self.m.w32(eax, (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3DEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E3DEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3DEE);
                self.m.w32(eax, (9));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3DFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1150(&mut r) { self.gen_bt.push(0x5E3DFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3DFE);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x5E3DCC;
                continue;
            }
            0x5E3E03 => {
                ecx = eax;
                fl_c = (((ecx as i32) >> (5 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (5 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ebx = ecx.wrapping_mul(4).wrapping_add(0x8C3000);
                esi = eax;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                ecx = self.m.r32(ebx);
                ecx = (self.m.r8(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4)) as u32);
                ecx = ecx & 1;
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3DE2; continue; }
                pc = 0x5E3E23;
                continue;
            }
            0x5E3E23 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3E29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d72e4(&mut r) { self.gen_bt.push(0x5E3E29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3E29);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_sub(4), (edi));
                eax = self.m.r32(ebx);
                fl_a = (((self.m.r8(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5E3E4C; continue; }
                pc = 0x5E3E36;
                continue;
            }
            0x5E3E36 => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3E44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e37df(&mut r) { self.gen_bt.push(0x5E3E44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3E44);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x5E3E62;
                continue;
            }
            0x5E3E4C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3E51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E3E51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3E51);
                self.m.w32(eax, (9));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3E5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b32(&mut r) { self.gen_bt.push(0x5E3E5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3E5C);
                self.m.w32(eax, (edi));
                { let v = (self.m.r32(ebp.wrapping_sub(0x1C)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(0x1C), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0;
                pc = 0x5E3E62;
                continue;
            }
            0x5E3E62 => {
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFE));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3E6E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e3e77(&mut r) { self.gen_bt.push(0x5E3E6E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3E6E);
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                pc = 0x5E3E71;
                continue;
            }
            0x5E3E71 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3E76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d99f1(&mut r) { self.gen_bt.push(0x5E3E76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3DA5, 0x5E3E76);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5e3e77 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e3e77(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E3E77, 0);
        let mut pc = 0x5E3E77u32;
        loop {
            match pc {
            0x5E3E77 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3E7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7384(&mut r) { self.gen_bt.push(0x5E3E7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3E77, 0x5E3E7F);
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

    /// WA 0x5e3f62 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5e3f62(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5E3F62, 0);
        let mut pc = 0x5E3F62u32;
        loop {
            match pc {
            0x5E3F62 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3F6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d7273(&mut r) { self.gen_bt.push(0x5E3F6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3F62, 0x5E3F6D);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x5E3F83; continue; }
                pc = 0x5E3F73;
                continue;
            }
            0x5E3F73 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3F78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b1f(&mut r) { self.gen_bt.push(0x5E3F78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3F62, 0x5E3F78);
                self.m.w32(eax, (9));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5E3F83 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A360);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3F95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3F95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3F62, 0x5E3F95);
                edi = eax;
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5E3FA4; continue; }
                pc = 0x5E3F9C;
                continue;
            }
            0x5E3F9C => {
                let tgt = self.m.r32(0x61A3DC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3FA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5E3FA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3F62, 0x5E3FA2);
                pc = 0x5E3FA6;
                continue;
            }
            0x5E3FA4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5E3FA6;
                continue;
            }
            0x5E3FA6 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5E3FB6; continue; }
                pc = 0x5E3FAA;
                continue;
            }
            0x5E3FAA => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5E3FB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6b45(&mut r) { self.gen_bt.push(0x5E3FB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5E3F62, 0x5E3FB0);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5E3FD1;
                continue;
            }
            0x5E3FB6 => {
                eax = esi;
                esi = esi & 0x1F;
                fl_a = esi; fl_b = 0;
                esi = esi.wrapping_mul(0x38);
                fl_c = (((eax as i32) >> (5 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (5 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x8C3000));
                eax = eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4);
                { let v = ((self.m.r8(eax) as u32) & 0xFD) as u8; self.m.w8(eax, v); }
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = 0;
                eax = edi;
                pc = 0x5E3FD1;
                continue;
            }
            0x5E3FD1 => {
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

    /// WA 0x5e1470: the hand-written shim `sh_allrem`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5e1470(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_allrem(r);
        self.gen_sp = sp_save;
        res
    }

    /// WA 0x5e1530: the hand-written shim `sh_aulldiv`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_5e1530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_aulldiv(r);
        self.gen_sp = sp_save;
        res
    }

}
