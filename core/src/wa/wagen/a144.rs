//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x510260 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_510260(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x510260, 0);
        let mut pc = 0x510260u32;
        loop {
            match pc {
            0x510260 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esi.wrapping_add(0x158));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x10C));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= 0 { pc = 0x5102A3; continue; }
                pc = 0x51028D;
                continue;
            }
            0x51028D => {
                ebx = self.m.r32(ecx.wrapping_add(0x3608));
                fl_a = ebx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5102AA; continue; }
                pc = 0x51029B;
                continue;
            }
            0x51029B => {
                ebx = self.m.r32(ecx.wrapping_add(0x3604));
                pc = 0x5102AA;
                continue;
            }
            0x5102A3 => {
                ebx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x5102AA;
                continue;
            }
            0x5102AA => {
                fl_a = self.m.r32(esi.wrapping_add(0x184)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510360; continue; }
                pc = 0x5102B7;
                continue;
            }
            0x5102B7 => {
                eax = 0x395;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x8150)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x180));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x180)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5102DB; continue; }
                pc = 0x5102D6;
                continue;
            }
            0x5102D6 => {
                eax = 0x10000;
                pc = 0x5102DB;
                continue;
            }
            0x5102DB => {
                edx = 0x20000;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edi; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5102F8; continue; }
                pc = 0x5102F3;
                continue;
            }
            0x5102F3 => {
                edi = 0x10000;
                pc = 0x5102F8;
                continue;
            }
            0x5102F8 => {
                eax = self.m.r32(ecx.wrapping_add(0x7324));
                ecx = self.m.r32(ecx.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x360));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x31B);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510329);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x510329); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510260, 0x510329);
                edi = edi.wrapping_mul(0x37);
                edx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ebx.wrapping_mul(4).wrapping_add(0xD0103);
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                fl_a = edx; fl_b = 0x2A0000;
                edx = edx.wrapping_sub(0x2A0000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510360);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x510360); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510260, 0x510360);
                pc = 0x510360;
                continue;
            }
            0x510360 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x510370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_510370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x510370, 0);
        let mut pc = 0x510370u32;
        loop {
            match pc {
            0x510370 => {
                fl_a = self.m.r32(eax.wrapping_add(0x1C4)); fl_b = 1;
                if fl_a != fl_b { pc = 0x51039B; continue; }
                pc = 0x510379;
                continue;
            }
            0x510379 => {
                ecx = self.m.r32(eax.wrapping_add(0x84));
                edx = self.m.r32(eax.wrapping_add(0x88));
                self.m.w32(eax.wrapping_add(0x1C4), (2));
                self.m.w32(eax.wrapping_add(0x1CC), (ecx));
                self.m.w32(eax.wrapping_add(0x1D0), (edx));
                pc = 0x51039B;
                continue;
            }
            0x51039B => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5103a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5103a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5103A0, 0);
        let mut pc = 0x5103A0u32;
        loop {
            match pc {
            0x5103A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x1C4));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x510422; continue; }
                pc = 0x5103AB;
                continue;
            }
            0x5103AB => {
                ecx = self.m.r32(eax.wrapping_add(0x158));
                fl_a = ecx & ecx; fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x84));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x88));
                if (fl_a as i32) >= 0 { pc = 0x5103DC; continue; }
                pc = 0x5103C6;
                continue;
            }
            0x5103C6 => {
                ecx = self.m.r32(edx.wrapping_add(0x3608));
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5103E3; continue; }
                pc = 0x5103D4;
                continue;
            }
            0x5103D4 => {
                ecx = self.m.r32(edx.wrapping_add(0x3604));
                pc = 0x5103E3;
                continue;
            }
            0x5103DC => {
                ecx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x5103E3;
                continue;
            }
            0x5103E3 => {
                fl_a = ebx; fl_b = 2;
                if fl_a != fl_b { pc = 0x5103F4; continue; }
                pc = 0x5103E8;
                continue;
            }
            0x5103E8 => {
                esi = self.m.r32(eax.wrapping_add(0x1CC));
                edi = self.m.r32(eax.wrapping_add(0x1D0));
                pc = 0x5103F4;
                continue;
            }
            0x5103F4 => {
                eax = self.m.r32(eax.wrapping_add(0x1C8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x80000;
                esi = esi.wrapping_add(0x80000);
                fl_a = esi; fl_b = addo;
                ecx = ecx.wrapping_mul(4).wrapping_add(0xCFFFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edx.wrapping_add(0x524));
                eax = edi.wrapping_sub(0x200000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510420);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x510420); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5103A0, 0x510420);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x510422;
                continue;
            }
            0x510422 => {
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

    /// WA 0x510430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_510430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x510430, 0);
        let mut pc = 0x510430u32;
        loop {
            match pc {
            0x510430 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5104C7; continue; }
                pc = 0x510442;
                continue;
            }
            0x510442 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 5;
                if fl_a == fl_b { pc = 0x510469; continue; }
                pc = 0x510456;
                continue;
            }
            0x510456 => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x1F) & 0xFF);
                if fl_a == fl_b { pc = 0x510469; continue; }
                pc = 0x510460;
                continue;
            }
            0x510460 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x1B) & 0xFF);
                ecx = 0xA;
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x51047A; continue; }
                pc = 0x510469;
                continue;
            }
            0x510469 => {
                fl_a = edx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x51047A; continue; }
                pc = 0x51046E;
                continue;
            }
            0x51046E => {
                eax = self.m.r32(esi.wrapping_add(0x2BC));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x510478)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                pc = 0x51047A;
                continue;
            }
            0x51047A => {
                self.m.w32(esi.wrapping_add(0x2BC), (edx));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x38);
                edx = esp.wrapping_add(0x3C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5104AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x5104AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x5104AC);
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5104C7; continue; }
                pc = 0x5104B3;
                continue;
            }
            0x5104B3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5104C7; continue; }
                pc = 0x5104BC;
                continue;
            }
            0x5104BC => {
                ecx = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                pc = 0x510600;
                continue;
            }
            0x5104C7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x510600 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B568; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x40;
                esp = esp.wrapping_sub(0x40);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                edi = self.m.r32(esi.wrapping_add(0x36C));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x44);
                edx = esp.wrapping_add(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51064E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x51064E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x51064E);
                edi = self.m.r32(edi);
                eax = edi;
                self.m.w32(esp.wrapping_add(0x44), (0xF));
                self.m.w32(esp.wrapping_add(0x40), (0));
                self.m.w8(esp.wrapping_add(0x30), (0) as u8);
                edx = eax.wrapping_add(1);
                pc = 0x510670;
                continue;
            }
            0x510670 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510670; continue; }
                pc = 0x510679;
                continue;
            }
            0x510679 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510686);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4035a0(&mut r) { self.gen_bt.push(0x510686); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x510686);
                self.m.w32(esp.wrapping_add(0x50), (0));
                eax = self.m.r32(esi.wrapping_add(0x174));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5106C6; continue; }
                pc = 0x510698;
                continue;
            }
            0x510698 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644AC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5106A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x5106A8);
                ecx = eax;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x5106B0;
                continue;
            }
            0x5106B0 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5106B0; continue; }
                pc = 0x5106B9;
                continue;
            }
            0x5106B9 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x5106C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x5106C6);
                pc = 0x5106C6;
                continue;
            }
            0x5106C6 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510726; continue; }
                pc = 0x5106CD;
                continue;
            }
            0x5106CD => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5106DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x5106DE);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x2BC)) as u32)) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                ecx = (ecx & 0xFF);
                edi = 5;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510704);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x510704); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x510704);
                ecx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x510710;
                continue;
            }
            0x510710 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510710; continue; }
                pc = 0x510719;
                continue;
            }
            0x510719 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510726);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x510726); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x510726);
                pc = 0x510726;
                continue;
            }
            0x510726 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510786; continue; }
                pc = 0x51072D;
                continue;
            }
            0x51072D => {
                fl_a = self.m.r32(esi.wrapping_add(0x2C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510743; continue; }
                pc = 0x510736;
                continue;
            }
            0x510736 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x6C4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51074E;
                continue;
            }
            0x510743 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51074E;
                continue;
            }
            0x51074E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x510754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x510754);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x650E58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510767);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x510767); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x510767);
                ecx = eax;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x510770;
                continue;
            }
            0x510770 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510770; continue; }
                pc = 0x510779;
                continue;
            }
            0x510779 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510786);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x510786); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x510786);
                pc = 0x510786;
                continue;
            }
            0x510786 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5107D9; continue; }
                pc = 0x51078D;
                continue;
            }
            0x51078D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edi = self.m.r32(esi.wrapping_add(0x2C4));
                { let v = 0x6C6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5107A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x5107A4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5107BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x5107BB);
                ecx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x5107C3;
                continue;
            }
            0x5107C3 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5107C3; continue; }
                pc = 0x5107CC;
                continue;
            }
            0x5107CC => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x5107D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x5107D9);
                pc = 0x5107D9;
                continue;
            }
            0x5107D9 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                edi = 0x10;
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = edi;
                if fl_a >= fl_b { pc = 0x5107EC; continue; }
                pc = 0x5107E8;
                continue;
            }
            0x5107E8 => {
                eax = esp.wrapping_add(0x30);
                pc = 0x5107EC;
                continue;
            }
            0x5107EC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xFC));
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548020(&mut r) { self.gen_bt.push(0x5107FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x5107FF);
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = edi;
                if fl_a < fl_b { pc = 0x510812; continue; }
                pc = 0x510805;
                continue;
            }
            0x510805 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51080F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x51080F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510430, 0x51080F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x510812;
                continue;
            }
            0x510812 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x4C;
                esp = esp.wrapping_add(0x4C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5104d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5104d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5104D0, 0);
        let mut pc = 0x5104D0u32;
        loop {
            match pc {
            0x5104D0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51053B; continue; }
                pc = 0x5104E0;
                continue;
            }
            0x5104E0 => {
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5104EE; continue; }
                pc = 0x5104E5;
                continue;
            }
            0x5104E5 => {
                edi = self.m.r32(esi.wrapping_add(0x2C0));
                edi = edi ^ 1;
                fl_a = edi; fl_b = 0;
                pc = 0x5104EE;
                continue;
            }
            0x5104EE => {
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x3C);
                edx = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51051A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x51051A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x51051A);
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x2C0), (edi));
                if fl_a == fl_b { pc = 0x51053B; continue; }
                pc = 0x510527;
                continue;
            }
            0x510527 => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51053B; continue; }
                pc = 0x510530;
                continue;
            }
            0x510530 => {
                ecx = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                pc = 0x510600;
                continue;
            }
            0x51053B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x510600 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B568; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x40;
                esp = esp.wrapping_sub(0x40);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                edi = self.m.r32(esi.wrapping_add(0x36C));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x44);
                edx = esp.wrapping_add(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51064E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x51064E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x51064E);
                edi = self.m.r32(edi);
                eax = edi;
                self.m.w32(esp.wrapping_add(0x44), (0xF));
                self.m.w32(esp.wrapping_add(0x40), (0));
                self.m.w8(esp.wrapping_add(0x30), (0) as u8);
                edx = eax.wrapping_add(1);
                pc = 0x510670;
                continue;
            }
            0x510670 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510670; continue; }
                pc = 0x510679;
                continue;
            }
            0x510679 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510686);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4035a0(&mut r) { self.gen_bt.push(0x510686); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x510686);
                self.m.w32(esp.wrapping_add(0x50), (0));
                eax = self.m.r32(esi.wrapping_add(0x174));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5106C6; continue; }
                pc = 0x510698;
                continue;
            }
            0x510698 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644AC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5106A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x5106A8);
                ecx = eax;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x5106B0;
                continue;
            }
            0x5106B0 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5106B0; continue; }
                pc = 0x5106B9;
                continue;
            }
            0x5106B9 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x5106C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x5106C6);
                pc = 0x5106C6;
                continue;
            }
            0x5106C6 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510726; continue; }
                pc = 0x5106CD;
                continue;
            }
            0x5106CD => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5106DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x5106DE);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x2BC)) as u32)) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                ecx = (ecx & 0xFF);
                edi = 5;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510704);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x510704); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x510704);
                ecx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x510710;
                continue;
            }
            0x510710 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510710; continue; }
                pc = 0x510719;
                continue;
            }
            0x510719 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510726);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x510726); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x510726);
                pc = 0x510726;
                continue;
            }
            0x510726 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510786; continue; }
                pc = 0x51072D;
                continue;
            }
            0x51072D => {
                fl_a = self.m.r32(esi.wrapping_add(0x2C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510743; continue; }
                pc = 0x510736;
                continue;
            }
            0x510736 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x6C4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51074E;
                continue;
            }
            0x510743 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51074E;
                continue;
            }
            0x51074E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x510754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x510754);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x650E58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510767);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x510767); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x510767);
                ecx = eax;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x510770;
                continue;
            }
            0x510770 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510770; continue; }
                pc = 0x510779;
                continue;
            }
            0x510779 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510786);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x510786); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x510786);
                pc = 0x510786;
                continue;
            }
            0x510786 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5107D9; continue; }
                pc = 0x51078D;
                continue;
            }
            0x51078D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edi = self.m.r32(esi.wrapping_add(0x2C4));
                { let v = 0x6C6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5107A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x5107A4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5107BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x5107BB);
                ecx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x5107C3;
                continue;
            }
            0x5107C3 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5107C3; continue; }
                pc = 0x5107CC;
                continue;
            }
            0x5107CC => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x5107D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x5107D9);
                pc = 0x5107D9;
                continue;
            }
            0x5107D9 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                edi = 0x10;
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = edi;
                if fl_a >= fl_b { pc = 0x5107EC; continue; }
                pc = 0x5107E8;
                continue;
            }
            0x5107E8 => {
                eax = esp.wrapping_add(0x30);
                pc = 0x5107EC;
                continue;
            }
            0x5107EC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xFC));
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548020(&mut r) { self.gen_bt.push(0x5107FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x5107FF);
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = edi;
                if fl_a < fl_b { pc = 0x510812; continue; }
                pc = 0x510805;
                continue;
            }
            0x510805 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51080F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x51080F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5104D0, 0x51080F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x510812;
                continue;
            }
            0x510812 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x4C;
                esp = esp.wrapping_add(0x4C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x510540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_510540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x510540, 0);
        let mut pc = 0x510540u32;
        loop {
            match pc {
            0x510540 => {
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if fl_a == 0 { pc = 0x5105ED; continue; }
                pc = 0x510555;
                continue;
            }
            0x510555 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 5;
                if fl_a == fl_b { pc = 0x510578; continue; }
                pc = 0x510569;
                continue;
            }
            0x510569 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x1B) & 0xFF);
                ecx = (ecx & !0xFF) | ((((fl_a as u8 as i8) >= (fl_b as u8 as i8)) as u32) & 0xFF);
                let addo = 9;
                ecx = ecx.wrapping_add(9);
                fl_a = ecx; fl_b = addo;
                pc = 0x510578;
                continue;
            }
            0x510578 => {
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x51058B; continue; }
                pc = 0x51057D;
                continue;
            }
            0x51057D => {
                eax = self.m.r32(esi.wrapping_add(0x2C4));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x510587)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = edx;
                pc = 0x51058B;
                continue;
            }
            0x51058B => {
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x40);
                edx = esp.wrapping_add(0x44);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5105B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x5105B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x5105B7);
                eax = self.m.r32(esi.wrapping_add(0x174));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x2C4), (edi));
                if (fl_a as i32) <= 0 { pc = 0x5105D1; continue; }
                pc = 0x5105C7;
                continue;
            }
            0x5105C7 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5105D1; continue; }
                pc = 0x5105CB;
                continue;
            }
            0x5105CB => {
                self.m.w32(esi.wrapping_add(0x2C4), (eax));
                pc = 0x5105D1;
                continue;
            }
            0x5105D1 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5105ED; continue; }
                pc = 0x5105D8;
                continue;
            }
            0x5105D8 => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5105ED; continue; }
                pc = 0x5105E1;
                continue;
            }
            0x5105E1 => {
                ecx = esi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                pc = 0x510600;
                continue;
            }
            0x5105ED => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x510600 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B568; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x40;
                esp = esp.wrapping_sub(0x40);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                edi = self.m.r32(esi.wrapping_add(0x36C));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x44);
                edx = esp.wrapping_add(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51064E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x51064E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x51064E);
                edi = self.m.r32(edi);
                eax = edi;
                self.m.w32(esp.wrapping_add(0x44), (0xF));
                self.m.w32(esp.wrapping_add(0x40), (0));
                self.m.w8(esp.wrapping_add(0x30), (0) as u8);
                edx = eax.wrapping_add(1);
                pc = 0x510670;
                continue;
            }
            0x510670 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510670; continue; }
                pc = 0x510679;
                continue;
            }
            0x510679 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510686);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4035a0(&mut r) { self.gen_bt.push(0x510686); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x510686);
                self.m.w32(esp.wrapping_add(0x50), (0));
                eax = self.m.r32(esi.wrapping_add(0x174));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5106C6; continue; }
                pc = 0x510698;
                continue;
            }
            0x510698 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644AC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5106A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x5106A8);
                ecx = eax;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x5106B0;
                continue;
            }
            0x5106B0 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5106B0; continue; }
                pc = 0x5106B9;
                continue;
            }
            0x5106B9 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x5106C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x5106C6);
                pc = 0x5106C6;
                continue;
            }
            0x5106C6 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510726; continue; }
                pc = 0x5106CD;
                continue;
            }
            0x5106CD => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5106DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x5106DE);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x2BC)) as u32)) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                ecx = (ecx & 0xFF);
                edi = 5;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510704);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x510704); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x510704);
                ecx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x510710;
                continue;
            }
            0x510710 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510710; continue; }
                pc = 0x510719;
                continue;
            }
            0x510719 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510726);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x510726); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x510726);
                pc = 0x510726;
                continue;
            }
            0x510726 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510786; continue; }
                pc = 0x51072D;
                continue;
            }
            0x51072D => {
                fl_a = self.m.r32(esi.wrapping_add(0x2C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510743; continue; }
                pc = 0x510736;
                continue;
            }
            0x510736 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x6C4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51074E;
                continue;
            }
            0x510743 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51074E;
                continue;
            }
            0x51074E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x510754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x510754);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x650E58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510767);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x510767); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x510767);
                ecx = eax;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x510770;
                continue;
            }
            0x510770 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510770; continue; }
                pc = 0x510779;
                continue;
            }
            0x510779 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510786);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x510786); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x510786);
                pc = 0x510786;
                continue;
            }
            0x510786 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5107D9; continue; }
                pc = 0x51078D;
                continue;
            }
            0x51078D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edi = self.m.r32(esi.wrapping_add(0x2C4));
                { let v = 0x6C6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5107A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x5107A4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5107BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x5107BB);
                ecx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x5107C3;
                continue;
            }
            0x5107C3 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5107C3; continue; }
                pc = 0x5107CC;
                continue;
            }
            0x5107CC => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x5107D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x5107D9);
                pc = 0x5107D9;
                continue;
            }
            0x5107D9 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                edi = 0x10;
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = edi;
                if fl_a >= fl_b { pc = 0x5107EC; continue; }
                pc = 0x5107E8;
                continue;
            }
            0x5107E8 => {
                eax = esp.wrapping_add(0x30);
                pc = 0x5107EC;
                continue;
            }
            0x5107EC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xFC));
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548020(&mut r) { self.gen_bt.push(0x5107FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x5107FF);
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = edi;
                if fl_a < fl_b { pc = 0x510812; continue; }
                pc = 0x510805;
                continue;
            }
            0x510805 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51080F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x51080F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510540, 0x51080F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x510812;
                continue;
            }
            0x510812 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x4C;
                esp = esp.wrapping_add(0x4C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x510600 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_510600(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x510600, 0);
        let mut pc = 0x510600u32;
        loop {
            match pc {
            0x510600 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B568; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x40;
                esp = esp.wrapping_sub(0x40);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                edi = self.m.r32(esi.wrapping_add(0x36C));
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x44);
                edx = esp.wrapping_add(0x2C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51064E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x51064E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x51064E);
                edi = self.m.r32(edi);
                eax = edi;
                self.m.w32(esp.wrapping_add(0x44), (0xF));
                self.m.w32(esp.wrapping_add(0x40), (0));
                self.m.w8(esp.wrapping_add(0x30), (0) as u8);
                edx = eax.wrapping_add(1);
                pc = 0x510670;
                continue;
            }
            0x510670 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510670; continue; }
                pc = 0x510679;
                continue;
            }
            0x510679 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510686);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4035a0(&mut r) { self.gen_bt.push(0x510686); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x510686);
                self.m.w32(esp.wrapping_add(0x50), (0));
                eax = self.m.r32(esi.wrapping_add(0x174));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5106C6; continue; }
                pc = 0x510698;
                continue;
            }
            0x510698 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644AC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5106A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x5106A8);
                ecx = eax;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x5106B0;
                continue;
            }
            0x5106B0 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5106B0; continue; }
                pc = 0x5106B9;
                continue;
            }
            0x5106B9 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x5106C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x5106C6);
                pc = 0x5106C6;
                continue;
            }
            0x5106C6 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510726; continue; }
                pc = 0x5106CD;
                continue;
            }
            0x5106CD => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5106DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5106DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x5106DE);
                ecx = (ecx & !0xFF) | (((self.m.r8(esi.wrapping_add(0x2BC)) as u32)) & 0xFF);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ((1) & 0xFF);
                ecx = (ecx & !0xFF) | (((ecx & 0xFF).wrapping_add(1)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = addo;
                ecx = (ecx & 0xFF);
                edi = 5;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 1;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510704);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x510704); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x510704);
                ecx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x510710;
                continue;
            }
            0x510710 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510710; continue; }
                pc = 0x510719;
                continue;
            }
            0x510719 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510726);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x510726); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x510726);
                pc = 0x510726;
                continue;
            }
            0x510726 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510786; continue; }
                pc = 0x51072D;
                continue;
            }
            0x51072D => {
                fl_a = self.m.r32(esi.wrapping_add(0x2C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510743; continue; }
                pc = 0x510736;
                continue;
            }
            0x510736 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x6C4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51074E;
                continue;
            }
            0x510743 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6C5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51074E;
                continue;
            }
            0x51074E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510754);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x510754); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x510754);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x650E58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510767);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x510767); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x510767);
                ecx = eax;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x510770;
                continue;
            }
            0x510770 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x510770; continue; }
                pc = 0x510779;
                continue;
            }
            0x510779 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510786);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x510786); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x510786);
                pc = 0x510786;
                continue;
            }
            0x510786 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5107D9; continue; }
                pc = 0x51078D;
                continue;
            }
            0x51078D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                edi = self.m.r32(esi.wrapping_add(0x2C4));
                { let v = 0x6C6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x5107A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x5107A4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6644BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x5107BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x5107BB);
                ecx = eax;
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                edi = ecx.wrapping_add(1);
                pc = 0x5107C3;
                continue;
            }
            0x5107C3 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5107C3; continue; }
                pc = 0x5107CC;
                continue;
            }
            0x5107CC => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_458440(&mut r) { self.gen_bt.push(0x5107D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x5107D9);
                pc = 0x5107D9;
                continue;
            }
            0x5107D9 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                edi = 0x10;
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = edi;
                if fl_a >= fl_b { pc = 0x5107EC; continue; }
                pc = 0x5107E8;
                continue;
            }
            0x5107E8 => {
                eax = esp.wrapping_add(0x30);
                pc = 0x5107EC;
                continue;
            }
            0x5107EC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xFC));
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5107FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548020(&mut r) { self.gen_bt.push(0x5107FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x5107FF);
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = edi;
                if fl_a < fl_b { pc = 0x510812; continue; }
                pc = 0x510805;
                continue;
            }
            0x510805 => {
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51080F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x51080F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510600, 0x51080F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x510812;
                continue;
            }
            0x510812 => {
                ecx = self.m.r32(esp.wrapping_add(0x48));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x4C;
                esp = esp.wrapping_add(0x4C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x510830 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_510830(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x510830, 0);
        let mut pc = 0x510830u32;
        loop {
            match pc {
            0x510830 => {
                eax = self.m.r32(esi.wrapping_add(0x188));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5108CE; continue; }
                pc = 0x510841;
                continue;
            }
            0x510841 => {
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC));
                edx = esi.wrapping_add(0x31B);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x17C), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51087A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x51087A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510830, 0x51087A);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x180), (edi));
                self.m.w32(esi.wrapping_add(0x184), (1));
                self.m.w32(esi.wrapping_add(0x3F8), (edi));
                self.m.w32(esi.wrapping_add(0x188), (edi));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40E4), (edi));
                eax = self.m.r32(esi.wrapping_add(0x158));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5108CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x5108CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510830, 0x5108CE);
                pc = 0x5108CE;
                continue;
            }
            0x5108CE => {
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

    /// WA 0x5108d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5108d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5108D0, 0);
        let mut pc = 0x5108D0u32;
        loop {
            match pc {
            0x5108D0 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = edi; fl_b = 2;
                esi = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x510B29; continue; }
                pc = 0x5108E4;
                continue;
            }
            0x5108E4 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x38));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x3C)));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = esp.wrapping_add(0x20);
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ecx = self.m.r32(edx.wrapping_add(0x5C4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51090C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51090C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5108D0, 0x51090C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x510B29; continue; }
                pc = 0x510914;
                continue;
            }
            0x510914 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFE;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x38), ((ebx & 0xFF)) as u8);
                if fl_a == 0 { pc = 0x510955; continue; }
                pc = 0x51092C;
                continue;
            }
            0x51092C => {
                ecx = (self.m.r8(eax.wrapping_add(0xD953)) as u32);
                ecx = ecx.wrapping_mul(edi);
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (0x7AE));
                pc = 0x510974;
                continue;
            }
            0x510955 => {
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                self.m.w32(esp.wrapping_add(0x10), (0xCCC));
                ecx = eax;
                pc = 0x510974;
                continue;
            }
            0x510974 => {
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ebp = ecx;
                fl_a = 0; fl_b = ebp;
                ebp = 0u32.wrapping_sub(ebp);
                fl_a = ebp; fl_b = ecx;
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x20000);
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x510B29; continue; }
                pc = 0x51099D;
                continue;
            }
            0x51099D => {
                pc = 0x5109A4;
                continue;
            }
            0x5109A0 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(esp.wrapping_add(0x38)) as u32)) & 0xFF);
                pc = 0x5109A4;
                continue;
            }
            0x5109A4 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x510A0A; continue; }
                pc = 0x5109A8;
                continue;
            }
            0x5109A8 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x10000);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x10000);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x510A14;
                continue;
            }
            0x510A0A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x510A14;
                continue;
            }
            0x510A14 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                edi = edi.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = edi; fl_b = addo;
                edx = self.m.r32(ecx.wrapping_add(0x528));
                ebx = self.m.r32(edx.wrapping_add(0x22C));
                edi = edi.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edi = edi.wrapping_add(0x3C6EF35F);
                fl_a = edi; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (edi));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x5CC));
                let addo = self.m.r32(edx.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(edx.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx.wrapping_add(0x45EC), (ecx));
                edx = eax;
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
                let addo = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x10)));
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0x45DC)); fl_b = eax;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = edi; fl_b = addo;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                let addo = 0x76;
                eax = eax.wrapping_add(0x76);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x34));
                eax = ebx;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x28)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x24));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x24)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x2C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = ebp;
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x34)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(edx.wrapping_mul(2)).wrapping_sub(0x8000);
                edx = ebp;
                edx = edx.wrapping_mul(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x8000);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(esp.wrapping_add(0x4C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x4C)));
                fl_a = ecx; fl_b = addo;
                eax = 0x80000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510B1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x510B1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5108D0, 0x510B1C);
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5109A0; continue; }
                pc = 0x510B29;
                continue;
            }
            0x510B29 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_510b40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x510B40, 0);
        let mut pc = 0x510B40u32;
        loop {
            match pc {
            0x510B40 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x834;
                esp = esp.wrapping_sub(0x834);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                eax = self.m.r32(ebx.wrapping_add(0x84));
                ecx = self.m.r32(ebx.wrapping_add(0x88));
                edx = self.m.r32(ebx.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x94));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(8), (eax));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x8C));
                eax = esi.wrapping_sub(0x1E);
                fl_a = eax; fl_b = 0x15;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if fl_a > fl_b { pc = 0x510C03; continue; }
                pc = 0x510B91;
                continue;
            }
            0x510B91 => {
                edx = (self.m.r8(eax.wrapping_add(0x512C54)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x512C40));
                continue;
            }
            0x510B9F => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x28C)); fl_b = edx;
                if fl_a == fl_b { pc = 0x510C05; continue; }
                pc = 0x510BA9;
                continue;
            }
            0x510BA9 => {
                eax = self.m.r32(ebx.wrapping_add(0x158));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x510BC8;
                continue;
            }
            0x510BB2 => {
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510C03; continue; }
                pc = 0x510BB8;
                continue;
            }
            0x510BB8 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510C03; continue; }
                pc = 0x510BC1;
                continue;
            }
            0x510BC1 => {
                ecx = self.m.r32(ebx.wrapping_add(0x158));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x510BC8;
                continue;
            }
            0x510BC8 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510BD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x510BD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510BD5);
                esi = ebx;
                self.m.w32(ebx.wrapping_add(0x164), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510BE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f730(&mut r) { self.gen_bt.push(0x510BE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510BE6);
                esi = self.m.r32(ebp.wrapping_add(0xC));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x394), (eax));
                self.m.w32(ebx.wrapping_add(0x38C), (eax));
                self.m.w32(ebx.wrapping_add(0x384), (eax));
                self.m.w32(ebx.wrapping_add(0x37C), (eax));
                pc = 0x510C03;
                continue;
            }
            0x510C03 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x510C05;
                continue;
            }
            0x510C05 => {
                eax = esi.wrapping_sub(0x1E);
                fl_a = eax; fl_b = 7;
                if fl_a > fl_b { pc = 0x510C2F; continue; }
                pc = 0x510C0D;
                continue;
            }
            0x510C0D => {
                eax = (self.m.r8(eax.wrapping_add(0x512C74)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x512C6C));
                continue;
            }
            0x510C1B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x28C)); fl_b = edx;
                if fl_a == fl_b { pc = 0x510C2F; continue; }
                pc = 0x510C23;
                continue;
            }
            0x510C23 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510C2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x510C2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510C2A);
                esi = self.m.r32(ebp.wrapping_add(0xC));
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x510C2F;
                continue;
            }
            0x510C2F => {
                eax = esi.wrapping_sub(1);
                fl_a = eax; fl_b = 0x80;
                if fl_a > fl_b { pc = 0x511EA5; continue; }
                pc = 0x510C3D;
                continue;
            }
            0x510C3D => {
                ecx = (self.m.r8(eax.wrapping_add(0x512D54)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x512C7C));
                continue;
            }
            0x510C4B => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = self.m.r32(ebx.wrapping_add(0x100));
                edx = edx.wrapping_mul(0x51C);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x9C);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                edx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40EC));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x17C), (edx));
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
            0x510C81 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x86;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x510C8E;
                continue;
            }
            0x510C8E => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510C99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x510C99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510C99);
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
            0x510CA2 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x86; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510CB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x510CB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510CB0);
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
            0x510CB9 => {
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 2;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x510CC3;
                continue;
            }
            0x510CC3 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(esi.wrapping_add(0xD9A4)) as u32) as u8 as i8 as i32) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x512DD8));
                continue;
            }
            0x510CDA => {
                edx = self.m.r32(edi.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x510CE9;
                continue;
            }
            0x510CE9 => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xFC));
                pc = 0x510D17;
                continue;
            }
            0x510CF3 => {
                edx = self.m.r32(edi);
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = edx.wrapping_mul(0xBB8);
                ecx = ecx.wrapping_mul(0xBB8);
                eax = esi;
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x765)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x765)) as u32)) & 0xFF);
                pc = 0x510D17;
                continue;
            }
            0x510D17 => {
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x510D1D;
                continue;
            }
            0x510D1D => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x148)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x510D69; continue; }
                pc = 0x510D27;
                continue;
            }
            0x510D27 => {
                eax = self.m.r32(esi.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x5F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x510D69; continue; }
                pc = 0x510D32;
                continue;
            }
            0x510D32 => {
                fl_a = eax; fl_b = 0x86;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x510D48; continue; }
                pc = 0x510D39;
                continue;
            }
            0x510D39 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x510D48; continue; }
                pc = 0x510D41;
                continue;
            }
            0x510D41 => {
                fl_a = eax; fl_b = 0x8B;
                if fl_a != fl_b { pc = 0x510D69; continue; }
                pc = 0x510D48;
                continue;
            }
            0x510D48 => {
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510D55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x510D55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510D55);
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x80012D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510D67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x510D67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510D67);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x510D69;
                continue;
            }
            0x510D69 => {
                self.m.w32(ebx.wrapping_add(0x148), (ecx));
                self.m.w32(ebx.wrapping_add(0x144), (ecx));
                self.m.w32(ebx.wrapping_add(0x340), (ecx));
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
            0x510D84 => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xFC));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x510D92;
                continue;
            }
            0x510D92 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x510DA1;
                continue;
            }
            0x510DA1 => {
                edi = self.m.r32(edi.wrapping_add(0x1C));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(edx.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(edx.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x510DBD;
                continue;
            }
            0x510DBD => {
                fl_a = self.m.r32(edi.wrapping_add(0x34)); fl_b = 0xF;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x510DC7;
                continue;
            }
            0x510DC7 => {
                esi = 0x10000;
                self.m.w32(ebx.wrapping_add(0x388), (esi));
                self.m.w32(ebx.wrapping_add(0x38C), (esi));
                self.m.w32(ebx.wrapping_add(0x390), (esi));
                self.m.w32(ebx.wrapping_add(0x394), (esi));
                self.m.w32(ebx.wrapping_add(0x378), (esi));
                self.m.w32(ebx.wrapping_add(0x37C), (esi));
                self.m.w32(ebx.wrapping_add(0x380), (esi));
                self.m.w32(ebx.wrapping_add(0x384), (esi));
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
            0x510E05 => {
                eax = 1;
                fl_a = self.m.r32(ebx.wrapping_add(0x1C4)); fl_b = eax;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x510E16;
                continue;
            }
            0x510E16 => {
                self.m.w32(ebx.wrapping_add(0x1C8), (edx));
                self.m.w32(ebx.wrapping_add(0x1C4), (eax));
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
            0x510E2B => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510E32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_510370(&mut r) { self.gen_bt.push(0x510E32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510E32);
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
            0x510E3B => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510E42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e630(&mut r) { self.gen_bt.push(0x510E42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510E42);
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510E49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50fb10(&mut r) { self.gen_bt.push(0x510E49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510E49);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510E50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e500(&mut r) { self.gen_bt.push(0x510E50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510E50);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510E57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e5e0(&mut r) { self.gen_bt.push(0x510E57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510E57);
                fl_a = eax & eax; fl_b = 0;
                esi = 0x10000;
                if fl_a == 0 { pc = 0x510F85; continue; }
                pc = 0x510E64;
                continue;
            }
            0x510E64 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x164)); fl_b = 0x1F4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x510F85; continue; }
                pc = 0x510E74;
                continue;
            }
            0x510E74 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x378)); fl_b = 0;
                if fl_a == fl_b { pc = 0x510E8A; continue; }
                pc = 0x510E7D;
                continue;
            }
            0x510E7D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x388)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510F85; continue; }
                pc = 0x510E8A;
                continue;
            }
            0x510E8A => {
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510F08; continue; }
                pc = 0x510E93;
                continue;
            }
            0x510E93 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x1C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x510F08; continue; }
                pc = 0x510E9C;
                continue;
            }
            0x510E9C => {
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x5CC));
                eax = 0x84210843;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x510EDD; continue; }
                pc = 0x510EC0;
                continue;
            }
            0x510EC0 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x510EFE; continue; }
                pc = 0x510EC5;
                continue;
            }
            0x510EC5 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0xF0);
                edx = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x7714));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x510EF3;
                continue;
            }
            0x510EDD => {
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                eax = eax.wrapping_mul(0xF0);
                ecx = self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x7744));
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x510EF3;
                continue;
            }
            0x510EF3 => {
                eax = esi;
                ecx = esi;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510EFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x510EFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510EFE);
                pc = 0x510EFE;
                continue;
            }
            0x510EFE => {
                self.m.w32(ebx.wrapping_add(0x164), (0));
                pc = 0x510F08;
                continue;
            }
            0x510F08 => {
                eax = self.m.r32(ebx.wrapping_add(0x170));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                self.m.w32(ebx.wrapping_add(0x38C), (esi));
                self.m.w32(ebx.wrapping_add(0x394), (esi));
                self.m.w32(ebx.wrapping_add(0x37C), (esi));
                self.m.w32(ebx.wrapping_add(0x384), (esi));
                self.m.w32(esp.wrapping_add(0xC), (edi));
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if fl_a == fl_b { pc = 0x510F7B; continue; }
                pc = 0x510F34;
                continue;
            }
            0x510F34 => {
                edx = esp.wrapping_add(0x20);
                eax = eax.wrapping_mul(0x1D0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = self.m.r32(edx.wrapping_add(0x510));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_add(0x510)));
                fl_a = eax; fl_b = addo;
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x48);
                edx = esp.wrapping_add(0x40);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x510F6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x510F6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x510F6F);
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = edi;
                if fl_a != fl_b { pc = 0x510F85; continue; }
                pc = 0x510F75;
                continue;
            }
            0x510F75 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = edi;
                if fl_a != fl_b { pc = 0x510F85; continue; }
                pc = 0x510F7B;
                continue;
            }
            0x510F7B => {
                self.m.w32(ebx.wrapping_add(0x3A0), (1));
                pc = 0x510F85;
                continue;
            }
            0x510F85 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x510F92;
                continue;
            }
            0x510F92 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7640));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x3A4));
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x510FA7;
                continue;
            }
            0x510FA7 => {
                self.m.w32(ebx.wrapping_add(0x394), (esi));
                self.m.w32(ebx.wrapping_add(0x37C), (esi));
                edx = self.m.r32(eax.wrapping_add(0x7640));
                self.m.w32(ebx.wrapping_add(0x3A4), (edx));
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
            0x510FC8 => {
                eax = 1;
                self.m.w32(ebx.wrapping_add(0x14C), (eax));
                self.m.w32(ebx.wrapping_add(0x140), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x64;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x510FE5;
                continue;
            }
            0x510FE5 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x7E40)) as u32)) & 0xFF);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((5) & 0xFF);
                if fl_a < fl_b { pc = 0x510FF8; continue; }
                pc = 0x510FF3;
                continue;
            }
            0x510FF3 => {
                fl_a = eax; fl_b = 0x7B;
                if fl_a == fl_b { pc = 0x51100D; continue; }
                pc = 0x510FF8;
                continue;
            }
            0x510FF8 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((9) & 0xFF);
                if fl_a < fl_b { pc = 0x511002; continue; }
                pc = 0x510FFD;
                continue;
            }
            0x510FFD => {
                fl_a = eax; fl_b = 0x7C;
                if fl_a == fl_b { pc = 0x51100D; continue; }
                pc = 0x511002;
                continue;
            }
            0x511002 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51100D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51100D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51100D);
                pc = 0x51100D;
                continue;
            }
            0x51100D => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51101B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x51101B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51101B);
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
            0x511024 => {
                self.m.w32(ebx.wrapping_add(0x1C0), (1));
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
            0x511037 => {
                self.m.w32(ebx.wrapping_add(0x1C0), (edx));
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
            0x511046 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x33A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(ebx.wrapping_add(0x2B0), (edx));
                self.m.w32(ebx.wrapping_add(0x2DC), (edx));
                self.m.w32(ebx.wrapping_add(0x144), (edx));
                self.m.w8(ebx.wrapping_add(0x338), (0) as u8);
                if fl_a == fl_b { pc = 0x511071; continue; }
                pc = 0x511068;
                continue;
            }
            0x511068 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51106F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51fd40(&mut r) { self.gen_bt.push(0x51106F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51106F);
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x511071;
                continue;
            }
            0x511071 => {
                self.m.w32(ebx.wrapping_add(0x340), (edx));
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
            0x511080 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x4E;
                ecx = ecx.wrapping_sub(0x4E);
                fl_a = ecx; fl_b = 5;
                if fl_a >= fl_b { pc = 0x51109A; continue; }
                pc = 0x511094;
                continue;
            }
            0x511094 => {
                self.m.w32(ebx.wrapping_add(0x144), (edx));
                pc = 0x51109A;
                continue;
            }
            0x51109A => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5110AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5110AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5110AB);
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
            0x5110B4 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x9C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = edx;
                if fl_a != fl_b { pc = 0x5110E4; continue; }
                pc = 0x5110DA;
                continue;
            }
            0x5110DA => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x67;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5110E4;
                continue;
            }
            0x5110E4 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5110EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5110EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5110EF);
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
            0x5110F8 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x53;
                esi = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51110F; continue; }
                pc = 0x51110A;
                continue;
            }
            0x51110A => {
                esi = 1;
                pc = 0x51110F;
                continue;
            }
            0x51110F => {
                eax = self.m.r32(ebx.wrapping_add(0x144));
                fl_a = esi & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x511EB6; continue; }
                pc = 0x51111D;
                continue;
            }
            0x51111D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x86;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x51112A;
                continue;
            }
            0x51112A => {
                edi = self.m.r32(edi.wrapping_add(8));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x511170; continue; }
                pc = 0x511131;
                continue;
            }
            0x511131 => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                edi = edi.wrapping_mul(0x51C);
                edi = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                edx = edx.wrapping_mul(0x51C);
                fl_a = edi; fl_b = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                if fl_a != fl_b { pc = 0x51115E; continue; }
                pc = 0x511153;
                continue;
            }
            0x511153 => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0xD95C)) as u32)) & 0xFF);
                pc = 0x511167;
                continue;
            }
            0x51115E => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (ecx & !0xFF) | (((self.m.r8(edx.wrapping_add(0xD95D)) as u32)) & 0xFF);
                pc = 0x511167;
                continue;
            }
            0x511167 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x511EB6; continue; }
                pc = 0x511170;
                continue;
            }
            0x511170 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                let addo = edx;
                { let v = (self.m.r32(ebx.wrapping_add(0x148)).wrapping_add(edx)); self.m.w32(ebx.wrapping_add(0x148), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x148)); fl_b = addo;
                edx = self.m.r32(ebx.wrapping_add(0x100));
                eax = eax | esi;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x144), (eax));
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                self.m.w32(esp.wrapping_add(0x438), (eax));
                eax = self.m.r32(ecx);
                ecx = esp.wrapping_add(0x438);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x450), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = ebx;
                self.m.w32(esp.wrapping_add(0x450), (edx));
                self.m.w32(esp.wrapping_add(0x458), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5111CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x5111CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5111CC);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6CF;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5111DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x5111DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5111DD);
                ecx = ebx.wrapping_add(0x2F0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xFFFFFFEA;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5111F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x5111F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5111F2);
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
            0x5111FB => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x86;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x511208;
                continue;
            }
            0x511208 => {
                ecx = self.m.r32(ebx.wrapping_add(0x148));
                fl_a = ecx; fl_b = edx;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x511216;
                continue;
            }
            0x511216 => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = self.m.r32(ebx.wrapping_add(0x100));
                edx = edx.wrapping_mul(0x51C);
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x9C);
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                esi = eax.wrapping_add(edx.wrapping_mul(1));
                eax = self.m.r32(ebx.wrapping_add(0x340));
                edx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = self.m.r32(esi.wrapping_add(0x40EC));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x40EC)));
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x188;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511259; continue; }
                pc = 0x511253;
                continue;
            }
            0x511253 => {
                self.m.w32(ebx.wrapping_add(0x340), (ecx));
                pc = 0x511259;
                continue;
            }
            0x511259 => {
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x511263; continue; }
                pc = 0x51125E;
                continue;
            }
            0x51125E => {
                eax = 1;
                pc = 0x511263;
                continue;
            }
            0x511263 => {
                ecx = self.m.r32(esi.wrapping_add(0x40EC));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x511271;
                continue;
            }
            0x511271 => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = self.m.r32(edi.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x511280;
                continue;
            }
            0x511280 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                pc = 0x51128A;
                continue;
            }
            0x51128A => {
                if fl_a == fl_b { pc = 0x511292; continue; }
                pc = 0x51128C;
                continue;
            }
            0x51128C => {
                let addo = ecx;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(ecx)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x511292;
                continue;
            }
            0x511292 => {
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x51129A;
                continue;
            }
            0x51129A => {
                eax = self.m.r32(esi.wrapping_add(0x40EC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x5112A8;
                continue;
            }
            0x5112A8 => {
                edx = eax;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x5112B0; continue; }
                pc = 0x5112AE;
                continue;
            }
            0x5112AE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5112B0;
                continue;
            }
            0x5112B0 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5112C4; continue; }
                pc = 0x5112BE;
                continue;
            }
            0x5112BE => {
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x5112C4;
                continue;
            }
            0x5112C4 => {
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x40E4)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x40E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x40E4)); fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x100));
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                esi = esi.wrapping_mul(0x9C);
                ecx = ecx.wrapping_mul(0x51C);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x40EC), (edx));
                fl_a = self.m.r32(ebx.wrapping_add(0x184)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511301; continue; }
                pc = 0x5112F7;
                continue;
            }
            0x5112F7 => {
                self.m.w32(ebx.wrapping_add(0x180), (0));
                pc = 0x511301;
                continue;
            }
            0x511301 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x511309;
                continue;
            }
            0x511309 => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x6D;
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                pc = 0x51132E;
                continue;
            }
            0x51132E => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511339);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x511339); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511339);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x511341;
                continue;
            }
            0x511341 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511357);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x511357); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511357);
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
            0x511360 => {
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(edi);
                ecx = ecx.wrapping_mul(0x9C);
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = edx & edx; fl_b = 0;
                esi = ecx.wrapping_add(eax.wrapping_mul(1));
                if (fl_a as i32) < 0 { pc = 0x5113C0; continue; }
                pc = 0x511386;
                continue;
            }
            0x511386 => {
                ecx = self.m.r32(esi.wrapping_add(0x40EC));
                eax = ecx;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51139A; continue; }
                pc = 0x511395;
                continue;
            }
            0x511395 => {
                eax = 1;
                pc = 0x51139A;
                continue;
            }
            0x51139A => {
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x5113A2;
                continue;
            }
            0x5113A2 => {
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = self.m.r32(edi.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5113B1;
                continue;
            }
            0x5113B1 => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                pc = 0x51128A;
                continue;
            }
            0x5113C0 => {
                edx = self.m.r32(esi.wrapping_add(0x40EC));
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                fl_a = self.m.r32(edi.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5113D6;
                continue;
            }
            0x5113D6 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5113E8; continue; }
                pc = 0x5113E2;
                continue;
            }
            0x5113E2 => {
                let addo = edx;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(edx)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x5113E8;
                continue;
            }
            0x5113E8 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x5113F0;
                continue;
            }
            0x5113F0 => {
                eax = self.m.r32(esi.wrapping_add(0x40EC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x5113FE;
                continue;
            }
            0x5113FE => {
                ecx = eax;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x511406; continue; }
                pc = 0x511404;
                continue;
            }
            0x511404 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x511406;
                continue;
            }
            0x511406 => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                pc = 0x511409;
                continue;
            }
            0x511409 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = (((self.m.r8(edx.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51141A; continue; }
                pc = 0x511414;
                continue;
            }
            0x511414 => {
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x51141A;
                continue;
            }
            0x51141A => {
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x40E4)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x40E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x40E4)); fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x100));
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                esi = esi.wrapping_mul(0x9C);
                edx = edx.wrapping_mul(0x51C);
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x40EC), (ecx));
                fl_a = self.m.r32(ebx.wrapping_add(0x184)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511457; continue; }
                pc = 0x51144D;
                continue;
            }
            0x51144D => {
                self.m.w32(ebx.wrapping_add(0x180), (0));
                pc = 0x511457;
                continue;
            }
            0x511457 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x51145F;
                continue;
            }
            0x51145F => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x100));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x6D;
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x34), (edx));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                pc = 0x51132E;
                continue;
            }
            0x511489 => {
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x511498;
                continue;
            }
            0x511498 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = edx;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x5114A4;
                continue;
            }
            0x5114A4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x108)); fl_b = edx;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5114B0;
                continue;
            }
            0x5114B0 => {
                ecx = (((self.m.r16(edi.wrapping_add(8)) as u32) as u16 as i16 as i32) as u32);
                edx = (((self.m.r16(edi.wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                eax = self.m.r32(ebx);
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 0x7D1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5114D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5114D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5114D8);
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
            0x5114E1 => {
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5114F0;
                continue;
            }
            0x5114F0 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = edx;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x5114FC;
                continue;
            }
            0x5114FC => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = edx;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x511508;
                continue;
            }
            0x511508 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51155E; continue; }
                pc = 0x511519;
                continue;
            }
            0x511519 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x51152A;
                continue;
            }
            0x51152A => {
                fl_a = ecx; fl_b = 0x21;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511545; continue; }
                pc = 0x51152F;
                continue;
            }
            0x51152F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x288)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x511545; continue; }
                pc = 0x511538;
                continue;
            }
            0x511538 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x284)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x511545; continue; }
                pc = 0x511541;
                continue;
            }
            0x511541 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x51154A;
                continue;
            }
            0x511545 => {
                ecx = 1;
                pc = 0x51154A;
                continue;
            }
            0x51154A => {
                eax = self.m.r32(edi.wrapping_add(0x10));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x511555;
                continue;
            }
            0x511555 => {
                fl_a = eax; fl_b = 0x12;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x51155E;
                continue;
            }
            0x51155E => {
                eax = (((self.m.r16(edi.wrapping_add(8)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x2E0), (eax));
                ecx = (((self.m.r16(edi.wrapping_add(0xA)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x2E4), (ecx));
                edx = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(ebx.wrapping_add(0x288));
                self.m.w32(ebx.wrapping_add(0x2E8), (edx));
                eax = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                fl_a = self.m.r32(ebx.wrapping_add(0x284)); fl_b = ecx;
                self.m.w32(ebx.wrapping_add(0x2EC), (eax));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x51159F;
                continue;
            }
            0x51159F => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5115A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x5115A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5115A6);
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
            0x5115AF => {
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5115BE;
                continue;
            }
            0x5115BE => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = edx;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5115CA;
                continue;
            }
            0x5115CA => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 1;
                eax = ecx.wrapping_add(4);
                if fl_a == fl_b { pc = 0x5115EF; continue; }
                pc = 0x5115E1;
                continue;
            }
            0x5115E1 => {
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x1B) & 0xFF);
                eax = ecx.wrapping_add(8);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x5115EF; continue; }
                pc = 0x5115ED;
                continue;
            }
            0x5115ED => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5115EF;
                continue;
            }
            0x5115EF => {
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51160A; continue; }
                pc = 0x5115F8;
                continue;
            }
            0x5115F8 => {
                esi = self.m.r32(edi.wrapping_add(8));
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = esi; fl_b = eax;
                if fl_a > fl_b { pc = 0x511EB6; continue; }
                pc = 0x51160A;
                continue;
            }
            0x51160A => {
                eax = self.m.r32(edi.wrapping_add(8));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                if fl_a != 0 { pc = 0x511622; continue; }
                pc = 0x511612;
                continue;
            }
            0x511612 => {
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x511622; continue; }
                pc = 0x51161B;
                continue;
            }
            0x51161B => {
                self.m.w32(edi.wrapping_add(8), (0xFF));
                pc = 0x511622;
                continue;
            }
            0x511622 => {
                edx = self.m.r32(edi.wrapping_add(8));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51162C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_510430(&mut r) { self.gen_bt.push(0x51162C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51162C);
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
            0x511635 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x511644;
                continue;
            }
            0x511644 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = edx;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x511650;
                continue;
            }
            0x511650 => {
                eax = self.m.r32(edi.wrapping_add(8));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51165A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5104d0(&mut r) { self.gen_bt.push(0x51165A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51165A);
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
            0x511663 => {
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x511672;
                continue;
            }
            0x511672 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = edx;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x51167E;
                continue;
            }
            0x51167E => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9D0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 5;
                if fl_a == fl_b { pc = 0x5116A1; continue; }
                pc = 0x511692;
                continue;
            }
            0x511692 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((0x1B) & 0xFF);
                ecx = (ecx & !0xFF) | ((((fl_a as u8 as i8) >= (fl_b as u8 as i8)) as u32) & 0xFF);
                let addo = 9;
                ecx = ecx.wrapping_add(9);
                fl_a = ecx; fl_b = addo;
                pc = 0x5116A1;
                continue;
            }
            0x5116A1 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5116BB; continue; }
                pc = 0x5116AA;
                continue;
            }
            0x5116AA => {
                eax = self.m.r32(edi.wrapping_add(8));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if fl_a > fl_b { pc = 0x511EB6; continue; }
                pc = 0x5116BB;
                continue;
            }
            0x5116BB => {
                eax = self.m.r32(edi.wrapping_add(8));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5116C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_510540(&mut r) { self.gen_bt.push(0x5116C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5116C5);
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
            0x5116CE => {
                ecx = self.m.r32(edi.wrapping_add(4));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5116DD;
                continue;
            }
            0x5116DD => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = edx;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5116E9;
                continue;
            }
            0x5116E9 => {
                eax = edi;
                edx = self.m.r32(eax.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5116FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51ae50(&mut r) { self.gen_bt.push(0x5116FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5116FA);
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
            0x511703 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51170A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e790(&mut r) { self.gen_bt.push(0x51170A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51170A);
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
            0x511713 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51171A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_510830(&mut r) { self.gen_bt.push(0x51171A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51171A);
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
            0x511723 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x40EC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511752);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f580(&mut r) { self.gen_bt.push(0x511752); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511752);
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
            0x51175B => {
                self.m.w32(ebx.wrapping_add(0x280), (2));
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
            0x51176E => {
                self.m.w32(ebx.wrapping_add(0x280), (1));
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
            0x511781 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x8B;
                if fl_a != fl_b { pc = 0x511795; continue; }
                pc = 0x51178A;
                continue;
            }
            0x51178A => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511795);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x511795); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511795);
                pc = 0x511795;
                continue;
            }
            0x511795 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5117A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x5117A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5117A3);
                ecx = self.m.r32(ebx.wrapping_add(0x158));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5117B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x5117B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5117B7);
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                esi = 0x10000;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x1BC), (eax));
                self.m.w32(ebx.wrapping_add(0x284), (eax));
                self.m.w32(ebx.wrapping_add(0x288), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edi = 1;
                self.m.w32(ebx.wrapping_add(0x388), (esi));
                self.m.w32(ebx.wrapping_add(0x38C), (esi));
                self.m.w32(ebx.wrapping_add(0x390), (esi));
                self.m.w32(ebx.wrapping_add(0x394), (esi));
                self.m.w32(ebx.wrapping_add(0x378), (esi));
                self.m.w32(ebx.wrapping_add(0x37C), (esi));
                self.m.w32(ebx.wrapping_add(0x380), (esi));
                self.m.w32(ebx.wrapping_add(0x384), (esi));
                esi = self.m.r32(ebx.wrapping_add(0x100));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x28C), (edi));
                self.m.w32(ebx.wrapping_add(0x104), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51182A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522500(&mut r) { self.gen_bt.push(0x51182A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51182A);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x69D;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51183D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x51183D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51183D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511848);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d540(&mut r) { self.gen_bt.push(0x511848); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511848);
                fl_a = self.m.r32(ebx.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511858; continue; }
                pc = 0x511851;
                continue;
            }
            0x511851 => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511858);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_510600(&mut r) { self.gen_bt.push(0x511858); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511858);
                pc = 0x511858;
                continue;
            }
            0x511858 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x164), (edx));
                eax = self.m.r32(ecx.wrapping_add(0x5D8));
                self.m.w32(ebx.wrapping_add(0x168), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD778));
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x511883;
                continue;
            }
            0x511883 => {
                fl_a = eax; fl_b = 0x103;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511899; continue; }
                pc = 0x51188A;
                continue;
            }
            0x51188A => {
                self.m.w32(ebx.wrapping_add(0x2E8), (edx));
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
            0x511899 => {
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
                self.m.w32(ebx.wrapping_add(0x2E0), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x77C4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x2E4), (eax));
                self.m.w32(ebx.wrapping_add(0x2E8), (esi));
                self.m.w32(ebx.wrapping_add(0x2EC), (1));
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
            0x5118DA => {
                ecx = self.m.r32(edi);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0xFC));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5118E8;
                continue;
            }
            0x5118E8 => {
                edx = self.m.r32(edi.wrapping_add(4));
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x100));
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5118F7;
                continue;
            }
            0x5118F7 => {
                self.m.w32(ebx.wrapping_add(0x154), (1));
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
            0x51190A => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x108), (1));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                esi = 0x1E7;
                if fl_a == fl_b { pc = 0x51195B; continue; }
                pc = 0x511925;
                continue;
            }
            0x511925 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x511934;
                continue;
            }
            0x511934 => {
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                edi = self.m.r32(ebx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edi = edi.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x51195B;
                continue;
            }
            0x51195B => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511963);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516930(&mut r) { self.gen_bt.push(0x511963); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511963);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x51196B;
                continue;
            }
            0x51196B => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511985; continue; }
                pc = 0x511976;
                continue;
            }
            0x511976 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51197D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x51197D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51197D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5110E4; continue; }
                pc = 0x511985;
                continue;
            }
            0x511985 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511990);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x511990); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511990);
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
            0x511999 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x170)); fl_b = 0x24;
                if fl_a == fl_b { pc = 0x5119B0; continue; }
                pc = 0x5119A2;
                continue;
            }
            0x5119A2 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5119B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x5119B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5119B0);
                pc = 0x5119B0;
                continue;
            }
            0x5119B0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x158));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5119C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x5119C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5119C4);
                self.m.w32(ebx.wrapping_add(0x108), (0));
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
            0x5119D7 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x68;
                eax = eax.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x5119F6; continue; }
                pc = 0x5119E2;
                continue;
            }
            0x5119E2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5119E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x5119E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5119E7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5119F6; continue; }
                pc = 0x5119EB;
                continue;
            }
            0x5119EB => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5119F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5119F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5119F6);
                pc = 0x5119F6;
                continue;
            }
            0x5119F6 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x284)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511A11; continue; }
                pc = 0x5119FF;
                continue;
            }
            0x5119FF => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511A11; continue; }
                pc = 0x511A08;
                continue;
            }
            0x511A08 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511A0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e790(&mut r) { self.gen_bt.push(0x511A0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511A0F);
                pc = 0x511A18;
                continue;
            }
            0x511A11 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511A18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x511A18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511A18);
                pc = 0x511A18;
                continue;
            }
            0x511A18 => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x284), (esi));
                self.m.w32(ebx.wrapping_add(0x288), (esi));
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511A2E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f7f0(&mut r) { self.gen_bt.push(0x511A2E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511A2E);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511A35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_510370(&mut r) { self.gen_bt.push(0x511A35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511A35);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                esi = 0x10000;
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x38C), (esi));
                self.m.w32(ebx.wrapping_add(0x394), (esi));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x37C), (edi));
                self.m.w32(ebx.wrapping_add(0x384), (edi));
                self.m.w32(ebx.wrapping_add(0x108), (edi));
                self.m.w32(ebx.wrapping_add(0x104), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511A75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522500(&mut r) { self.gen_bt.push(0x511A75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511A75);
                eax = self.m.r32(ebx.wrapping_add(0x44));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511A7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516930(&mut r) { self.gen_bt.push(0x511A7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511A7D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511AF8; continue; }
                pc = 0x511A81;
                continue;
            }
            0x511A81 => {
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511ABD; continue; }
                pc = 0x511A93;
                continue;
            }
            0x511A93 => {
                edx = self.m.r32(ebx.wrapping_add(0x100));
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                edx = edx.wrapping_mul(0x9C);
                eax = eax.wrapping_mul(0x51C);
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC)); fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x511ABD; continue; }
                pc = 0x511AB6;
                continue;
            }
            0x511AB6 => {
                self.m.w8(esp.wrapping_add(0x17), (1) as u8);
                pc = 0x511ACB;
                continue;
            }
            0x511ABD => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((4) & 0xFF);
                self.m.w8(esp.wrapping_add(0x17), (0) as u8);
                if fl_a >= fl_b { pc = 0x511AF8; continue; }
                pc = 0x511ACB;
                continue;
            }
            0x511ACB => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511AD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x511AD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511AD2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511AED; continue; }
                pc = 0x511AD6;
                continue;
            }
            0x511AD6 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x17)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x511AE6; continue; }
                pc = 0x511ADD;
                continue;
            }
            0x511ADD => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x511AF8; continue; }
                pc = 0x511AE6;
                continue;
            }
            0x511AE6 => {
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x511AEF;
                continue;
            }
            0x511AED => {
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x511AEF;
                continue;
            }
            0x511AEF => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511AF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x511AF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511AF8);
                pc = 0x511AF8;
                continue;
            }
            0x511AF8 => {
                edx = 0xE;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511B04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d80(&mut r) { self.gen_bt.push(0x511B04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511B04);
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = (((self.m.r8(esi.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x511B16; continue; }
                pc = 0x511B10;
                continue;
            }
            0x511B10 => {
                self.m.w32(ebx.wrapping_add(0x250), (edi));
                pc = 0x511B16;
                continue;
            }
            0x511B16 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                self.m.w32(ebx.wrapping_add(0x258), (edi));
                eax = self.m.r32(esi.wrapping_add(0x5D8));
                self.m.w32(ebx.wrapping_add(0x16C), (eax));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x168));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(0x168)));
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                let addo = 0x3E7;
                eax = eax.wrapping_add(0x3E7);
                fl_a = eax; fl_b = addo;
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                ecx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x590);
                edx = eax;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(ecx).wrapping_add(eax)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = addo;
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
            0x511B78 => {
                self.m.w32(ebx.wrapping_add(0x28C), (1));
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
            0x511B8B => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511B92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f7f0(&mut r) { self.gen_bt.push(0x511B92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511B92);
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
            0x511B9B => {
                eax = self.m.r32(ebx.wrapping_add(0x48));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511C17; continue; }
                pc = 0x511BA2;
                continue;
            }
            0x511BA2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x6D;
                if fl_a != fl_b { pc = 0x511C17; continue; }
                pc = 0x511BA8;
                continue;
            }
            0x511BA8 => {
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(0x7742F4, (ecx));
                edx = self.m.r32(ebx.wrapping_add(0x88));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = esp.wrapping_add(0xC);
                esi = esp.wrapping_add(0x10);
                self.m.w32(0x7742F8, (edx));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511BDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_518b80(&mut r) { self.gen_bt.push(0x511BDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511BDD);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x8150));
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                edi = (edi >> 16) | (edx.wrapping_shl(16));
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = addo;
                esi = ebx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511C15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x511C15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511C15);
                pc = 0x511C77;
                continue;
            }
            0x511C17 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511C7A; continue; }
                pc = 0x511C1D;
                continue;
            }
            0x511C1D => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x511C7A; continue; }
                pc = 0x511C21;
                continue;
            }
            0x511C21 => {
                eax = self.m.r32(ebx.wrapping_add(0x2D8));
                self.m.w32(0x8C1EBC, (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511C34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x511C34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511C34);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x8150)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511C7A; continue; }
                pc = 0x511C40;
                continue;
            }
            0x511C40 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x7B;
                eax = eax.wrapping_sub(0x7B);
                if fl_a == fl_b { pc = 0x511C69; continue; }
                pc = 0x511C48;
                continue;
            }
            0x511C48 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x511C7A; continue; }
                pc = 0x511C4D;
                continue;
            }
            0x511C4D => {
                edx = self.m.r32(ebx.wrapping_add(0x1E8));
                edi = ebx;
                self.m.w32(0x8C1EB8, (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511C60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5148e0(&mut r) { self.gen_bt.push(0x511C60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511C60);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511C67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_514050(&mut r) { self.gen_bt.push(0x511C67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511C67);
                pc = 0x511C77;
                continue;
            }
            0x511C69 => {
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511C70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5148e0(&mut r) { self.gen_bt.push(0x511C70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511C70);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511C77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513f90(&mut r) { self.gen_bt.push(0x511C77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511C77);
                pc = 0x511C77;
                continue;
            }
            0x511C77 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x511C7A;
                continue;
            }
            0x511C7A => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x64;
                if fl_a == fl_b { pc = 0x511D57; continue; }
                pc = 0x511C84;
                continue;
            }
            0x511C84 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x140)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511CBE; continue; }
                pc = 0x511C8D;
                continue;
            }
            0x511C8D => {
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x7E6C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511CBE; continue; }
                pc = 0x511CA0;
                continue;
            }
            0x511CA0 => {
                eax = eax.wrapping_mul(0x51C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x4618)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511CBE; continue; }
                pc = 0x511CB1;
                continue;
            }
            0x511CB1 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0x4628)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x511D57; continue; }
                pc = 0x511CBE;
                continue;
            }
            0x511CBE => {
                fl_a = self.m.r32(ebx.wrapping_add(0x104)); fl_b = 0;
                ecx = 1;
                if fl_a == fl_b { pc = 0x511CD1; continue; }
                pc = 0x511CCC;
                continue;
            }
            0x511CCC => {
                ecx = 0x64;
                pc = 0x511CD1;
                continue;
            }
            0x511CD1 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x8CEC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x511CE8; continue; }
                pc = 0x511CE0;
                continue;
            }
            0x511CE0 => {
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x7EA0)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0x7EA0), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7EA0)); fl_b = addo;
                pc = 0x511CEE;
                continue;
            }
            0x511CE8 => {
                fl_a = self.m.r32(eax.wrapping_add(0x7EA0)); fl_b = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x7EA0)).wrapping_sub(ecx)); self.m.w32(eax.wrapping_add(0x7EA0), v); }
                pc = 0x511CEE;
                continue;
            }
            0x511CEE => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511CF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513a90(&mut r) { self.gen_bt.push(0x511CF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511CF5);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511CFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50fb50(&mut r) { self.gen_bt.push(0x511CFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511CFA);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50fcd0(&mut r) { self.gen_bt.push(0x511D01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D01);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_510260(&mut r) { self.gen_bt.push(0x511D06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D06);
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5197d0(&mut r) { self.gen_bt.push(0x511D0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D0D);
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511D54; continue; }
                pc = 0x511D16;
                continue;
            }
            0x511D16 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x208)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511D25; continue; }
                pc = 0x511D1F;
                continue;
            }
            0x511D1F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f900(&mut r) { self.gen_bt.push(0x511D25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D25);
                pc = 0x511D25;
                continue;
            }
            0x511D25 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50fdc0(&mut r) { self.gen_bt.push(0x511D2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D2A);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51d680(&mut r) { self.gen_bt.push(0x511D2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D2F);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f810(&mut r) { self.gen_bt.push(0x511D36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D36);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7324));
                edx = self.m.r32(eax.wrapping_add(0x732C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500720(&mut r) { self.gen_bt.push(0x511D4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D4D);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5103a0(&mut r) { self.gen_bt.push(0x511D54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D54);
                pc = 0x511D54;
                continue;
            }
            0x511D54 => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                pc = 0x511D57;
                continue;
            }
            0x511D57 => {
                eax = self.m.r32(ebx.wrapping_add(0x48));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511D97; continue; }
                pc = 0x511D5E;
                continue;
            }
            0x511D5E => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x6D;
                if fl_a != fl_b { pc = 0x511D97; continue; }
                pc = 0x511D64;
                continue;
            }
            0x511D64 => {
                eax = self.m.r32(0x7742F4);
                edi = self.m.r32(0x7742F8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x511D77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D77);
                edi = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511D8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x511D8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511D8E);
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
            0x511D97 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511DD1; continue; }
                pc = 0x511D9D;
                continue;
            }
            0x511D9D => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x511DD1; continue; }
                pc = 0x511DA1;
                continue;
            }
            0x511DA1 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511DA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x511DA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511DA8);
                ecx = self.m.r32(0x8C1EBC);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x2D8), (ecx));
                fl_a = self.m.r32(edx.wrapping_add(0x8150)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511DD1; continue; }
                pc = 0x511DC0;
                continue;
            }
            0x511DC0 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x7C;
                if fl_a != fl_b { pc = 0x511DD1; continue; }
                pc = 0x511DC6;
                continue;
            }
            0x511DC6 => {
                eax = self.m.r32(0x8C1EB8);
                self.m.w32(ebx.wrapping_add(0x1E8), (eax));
                pc = 0x511DD1;
                continue;
            }
            0x511DD1 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511DE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x511DE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511DE5);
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
            0x511DEE => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9CE)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x511E45; continue; }
                pc = 0x511DFD;
                continue;
            }
            0x511DFD => {
                ecx = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = ecx; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x511E18; continue; }
                pc = 0x511E05;
                continue;
            }
            0x511E05 => {
                fl_a = ecx; fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x511E18; continue; }
                pc = 0x511E0D;
                continue;
            }
            0x511E0D => {
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511E45; continue; }
                pc = 0x511E16;
                continue;
            }
            0x511E16 => {
                pc = 0x511E3E;
                continue;
            }
            0x511E18 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x34C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) <= (fl_b as u8 as i8) { pc = 0x511E2A; continue; }
                pc = 0x511E21;
                continue;
            }
            0x511E21 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x511E3E; continue; }
                pc = 0x511E2A;
                continue;
            }
            0x511E2A => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x344), (ecx));
                self.m.w32(ebx.wrapping_add(0x348), (eax));
                pc = 0x511E3E;
                continue;
            }
            0x511E3E => {
                self.m.w8(ebx.wrapping_add(0x34C), (0) as u8);
                pc = 0x511E45;
                continue;
            }
            0x511E45 => {
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9C5)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x511E63; continue; }
                pc = 0x511E51;
                continue;
            }
            0x511E51 => {
                fl_a = self.m.r32(eax.wrapping_add(0xD9C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511E63; continue; }
                pc = 0x511E5A;
                continue;
            }
            0x511E5A => {
                fl_a = self.m.r32(eax.wrapping_add(0xD9B8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x511EA5; continue; }
                pc = 0x511E63;
                continue;
            }
            0x511E63 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x7C;
                if fl_a == fl_b { pc = 0x511EA5; continue; }
                pc = 0x511E69;
                continue;
            }
            0x511E69 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x60), (0x10000));
                if fl_a == fl_b { pc = 0x511EA5; continue; }
                pc = 0x511E79;
                continue;
            }
            0x511E79 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511E80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff9f0(&mut r) { self.gen_bt.push(0x511E80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511E80);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511E95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffaf0(&mut r) { self.gen_bt.push(0x511E95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511E95);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511EA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffa60(&mut r) { self.gen_bt.push(0x511EA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511EA2);
                esi = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x511EA5;
                continue;
            }
            0x511EA5 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511EB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x511EB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511EB6);
                pc = 0x511EB6;
                continue;
            }
            0x511EB6 => {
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
            0x511EBF => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511ED0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x511ED0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511ED0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511ED6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515650(&mut r) { self.gen_bt.push(0x511ED6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511ED6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x511EDA;
                continue;
            }
            0x511EDA => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x68;
                eax = eax.wrapping_sub(0x68);
                fl_a = eax; fl_b = 0x22;
                if fl_a > fl_b { pc = 0x511EEE; continue; }
                pc = 0x511EE5;
                continue;
            }
            0x511EE5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511EEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e800(&mut r) { self.gen_bt.push(0x511EEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511EEA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x511F34; continue; }
                pc = 0x511EEE;
                continue;
            }
            0x511EEE => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4128);
                if fl_a == fl_b { pc = 0x511F34; continue; }
                pc = 0x511F1C;
                continue;
            }
            0x511F1C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x258)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511F34; continue; }
                pc = 0x511F25;
                continue;
            }
            0x511F25 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2CC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511F34; continue; }
                pc = 0x511F2E;
                continue;
            }
            0x511F2E => {
                self.m.w32(eax, (0));
                pc = 0x511F34;
                continue;
            }
            0x511F34 => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x51C);
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4628)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x511F51;
                continue;
            }
            0x511F51 => {
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x54;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x511F61;
                continue;
            }
            0x511F61 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511F66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x511F66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511F66);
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
            0x511F6F => {
                ecx = self.m.r32(ebx.wrapping_add(0x158));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x511F83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x511F83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x511F83);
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
            0x511F8C => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(ecx.wrapping_add(0x24));
                if fl_a == 0 { pc = 0x511FD1; continue; }
                pc = 0x511F99;
                continue;
            }
            0x511F99 => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                edx = edx.wrapping_mul(0x51C);
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C));
                if fl_a != fl_b { pc = 0x511FC3; continue; }
                pc = 0x511FBB;
                continue;
            }
            0x511FBB => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0xD95C)) as u32)) & 0xFF);
                pc = 0x511FC9;
                continue;
            }
            0x511FC3 => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0xD95D)) as u32)) & 0xFF);
                pc = 0x511FC9;
                continue;
            }
            0x511FC9 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x511EB6; continue; }
                pc = 0x511FD1;
                continue;
            }
            0x511FD1 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x82;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x511FDF;
                continue;
            }
            0x511FDF => {
                fl_a = eax; fl_b = 0x83;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x511FEA;
                continue;
            }
            0x511FEA => {
                fl_a = eax; fl_b = 0x85;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x511FF5;
                continue;
            }
            0x511FF5 => {
                fl_a = eax; fl_b = 0x6D;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x511FFE;
                continue;
            }
            0x511FFE => {
                fl_a = eax; fl_b = 0x75;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x512007;
                continue;
            }
            0x512007 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0x76;
                if fl_a != fl_b { pc = 0x51203B; continue; }
                pc = 0x51200D;
                continue;
            }
            0x51200D => {
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(4));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51201F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501210(&mut r) { self.gen_bt.push(0x51201F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51201F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x512027;
                continue;
            }
            0x512027 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x73; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512032);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x512032); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512032);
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
            0x51203B => {
                fl_a = eax; fl_b = 0x86;
                if fl_a != fl_b { pc = 0x51208F; continue; }
                pc = 0x512042;
                continue;
            }
            0x512042 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edx = self.m.r32(ebp.wrapping_add(8));
                esi = self.m.r32(ebx.wrapping_add(0x90));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51205C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x51205C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51205C);
                self.m.w32(ebx.wrapping_add(0xD4), (0));
                pc = 0x512066;
                continue;
            }
            0x512066 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1F3;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & esi;
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x90), (edx));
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
            0x51208F => {
                fl_a = (((self.m.r8(esi.wrapping_add(0xD95B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5120A5; continue; }
                pc = 0x512098;
                continue;
            }
            0x512098 => {
                edx = (self.m.r8(esi.wrapping_add(0xD926)) as u32);
                self.m.w32(ebx.wrapping_add(0x15C), (edx));
                pc = 0x5120A5;
                continue;
            }
            0x5120A5 => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xD9;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5120C7; continue; }
                pc = 0x5120B4;
                continue;
            }
            0x5120B4 => {
                fl_a = eax; fl_b = 0x6F;
                if fl_a != fl_b { pc = 0x5120C7; continue; }
                pc = 0x5120B9;
                continue;
            }
            0x5120B9 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5120C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5120C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5120C7);
                pc = 0x5120C7;
                continue;
            }
            0x5120C7 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5120DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5120DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5120DB);
                esi = self.m.r32(ebx.wrapping_add(0xD4));
                self.m.w32(ebx.wrapping_add(0xD4), (0));
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(4));
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5120FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501210(&mut r) { self.gen_bt.push(0x5120FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5120FD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51210C; continue; }
                pc = 0x512101;
                continue;
            }
            0x512101 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x73; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51210C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51210C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51210C);
                pc = 0x51210C;
                continue;
            }
            0x51210C => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x512114;
                continue;
            }
            0x512114 => {
                let addo = esi;
                { let v = (self.m.r32(ebx.wrapping_add(0x204)).wrapping_add(esi)); self.m.w32(ebx.wrapping_add(0x204), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x204)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51212F; continue; }
                pc = 0x512123;
                continue;
            }
            0x512123 => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esi = eax;
                pc = 0x51212F;
                continue;
            }
            0x51212F => {
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(edi.wrapping_add(4));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51214A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5108d0(&mut r) { self.gen_bt.push(0x51214A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51214A);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51224F; continue; }
                pc = 0x51215A;
                continue;
            }
            0x51215A => {
                edi = self.m.r32(eax.wrapping_add(0x5F0));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edi = edi.wrapping_mul(esi);
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x512175; continue; }
                pc = 0x51216F;
                continue;
            }
            0x51216F => {
                let addo = edi;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(edi)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x512175;
                continue;
            }
            0x512175 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x51224F; continue; }
                pc = 0x51217D;
                continue;
            }
            0x51217D => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                edx = edx.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0x9C);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                esi = ecx.wrapping_add(edx.wrapping_mul(1));
                ecx = self.m.r32(esi.wrapping_add(0x40EC));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x51224F; continue; }
                pc = 0x5121A8;
                continue;
            }
            0x5121A8 => {
                edx = ecx;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x5121B0; continue; }
                pc = 0x5121AE;
                continue;
            }
            0x5121AE => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5121B0;
                continue;
            }
            0x5121B0 => {
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5121C4; continue; }
                pc = 0x5121BE;
                continue;
            }
            0x5121BE => {
                let addo = ecx;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(ecx)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x5121C4;
                continue;
            }
            0x5121C4 => {
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x40E4)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x40E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x40E4)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                esi = self.m.r32(ebx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                esi = esi.wrapping_mul(0x9C);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x40EC), (edx));
                fl_a = self.m.r32(ebx.wrapping_add(0x184)); fl_b = 0;
                if fl_a == fl_b { pc = 0x512201; continue; }
                pc = 0x5121F7;
                continue;
            }
            0x5121F7 => {
                self.m.w32(ebx.wrapping_add(0x180), (0));
                pc = 0x512201;
                continue;
            }
            0x512201 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x51224F; continue; }
                pc = 0x512205;
                continue;
            }
            0x512205 => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = self.m.r32(ebx.wrapping_add(0x100));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x6D;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x40), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512235);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x512235); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512235);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51224F; continue; }
                pc = 0x512239;
                continue;
            }
            0x512239 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51224F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51224F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51224F);
                pc = 0x51224F;
                continue;
            }
            0x51224F => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x51225C;
                continue;
            }
            0x51225C => {
                eax = self.m.r32(ebx.wrapping_add(0x94));
                esi = self.m.r32(ebx.wrapping_add(0x90));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(0x38));
                fl_a = ecx; fl_b = 0x70000;
                ecx = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51228E; continue; }
                pc = 0x512287;
                continue;
            }
            0x512287 => {
                { let v = 0x81; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x512293;
                continue;
            }
            0x51228E => {
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x512293;
                continue;
            }
            0x512293 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512295);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x512295); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512295);
                fl_a = esi; fl_b = 0xFFFF999A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5122A7; continue; }
                pc = 0x51229D;
                continue;
            }
            0x51229D => {
                self.m.w32(ebx.wrapping_add(0x1A8), (0xFFFFFFFF));
                pc = 0x5122A7;
                continue;
            }
            0x5122A7 => {
                fl_a = esi; fl_b = 0x6666;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x5122B3;
                continue;
            }
            0x5122B3 => {
                self.m.w32(ebx.wrapping_add(0x1A8), (1));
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
            0x5122C6 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                let addo = 0xD924;
                eax = eax.wrapping_add(0xD924);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x51230D; continue; }
                pc = 0x5122D8;
                continue;
            }
            0x5122D8 => {
                esi = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                esi = esi.wrapping_mul(0x51C);
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                if fl_a != fl_b { pc = 0x5122FF; continue; }
                pc = 0x5122FA;
                continue;
            }
            0x5122FA => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x38)) as u32)) & 0xFF);
                pc = 0x512302;
                continue;
            }
            0x5122FF => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x39)) as u32)) & 0xFF);
                pc = 0x512302;
                continue;
            }
            0x512302 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x511EB6; continue; }
                pc = 0x51230A;
                continue;
            }
            0x51230A => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                pc = 0x51230D;
                continue;
            }
            0x51230D => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x86;
                if fl_a != fl_b { pc = 0x512347; continue; }
                pc = 0x512317;
                continue;
            }
            0x512317 => {
                esi = self.m.r32(ebx.wrapping_add(0x90));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51232B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x51232B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51232B);
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512342);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x512342); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512342);
                pc = 0x512066;
                continue;
            }
            0x512347 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x160)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x512354;
                continue;
            }
            0x512354 => {
                ecx = 1;
                self.m.w32(ebx.wrapping_add(0x160), (ecx));
                fl_a = self.m.r32(edi); fl_b = 6;
                if fl_a != fl_b { pc = 0x51236A; continue; }
                pc = 0x512364;
                continue;
            }
            0x512364 => {
                self.m.w32(ebx.wrapping_add(0x2DC), (ecx));
                pc = 0x51236A;
                continue;
            }
            0x51236A => {
                fl_a = eax; fl_b = 0x82;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x512375;
                continue;
            }
            0x512375 => {
                fl_a = eax; fl_b = 0x83;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x512380;
                continue;
            }
            0x512380 => {
                fl_a = eax; fl_b = 0x85;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x51238B;
                continue;
            }
            0x51238B => {
                fl_a = eax; fl_b = 0x6D;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x512394;
                continue;
            }
            0x512394 => {
                fl_a = eax; fl_b = 0x75;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x51239D;
                continue;
            }
            0x51239D => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5123AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x5123AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5123AE);
                eax = self.m.r32(edi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x5123BF; continue; }
                pc = 0x5123B9;
                continue;
            }
            0x5123B9 => {
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x204)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x204), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x204)); fl_b = addo;
                pc = 0x5123BF;
                continue;
            }
            0x5123BF => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD95B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5123EC; continue; }
                pc = 0x5123CE;
                continue;
            }
            0x5123CE => {
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x90;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5123DF; continue; }
                pc = 0x5123DA;
                continue;
            }
            0x5123DA => {
                fl_a = self.m.r32(edi); fl_b = 0xA;
                if fl_a == fl_b { pc = 0x5123EC; continue; }
                pc = 0x5123DF;
                continue;
            }
            0x5123DF => {
                edx = (self.m.r8(eax.wrapping_add(0xD926)) as u32);
                self.m.w32(ebx.wrapping_add(0x15C), (edx));
                pc = 0x5123EC;
                continue;
            }
            0x5123EC => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = 8;
                esi = 0x10000;
                if fl_a > fl_b { pc = 0x512438; continue; }
                pc = 0x5123F8;
                continue;
            }
            0x5123F8 => {
                eax = (self.m.r8(eax.wrapping_add(0x512DF8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x512DE8));
                continue;
            }
            0x512406 => {
                self.m.w32(ebx.wrapping_add(0x218), (esi));
                pc = 0x512438;
                continue;
            }
            0x51240E => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD926)) as u32);
                self.m.w32(ebx.wrapping_add(0x15C), (edx));
                pc = 0x512438;
                continue;
            }
            0x512420 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x2B0)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x2B0), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x2B0)); fl_b = addo;
                ecx = self.m.r32(ebx.wrapping_add(0x2B0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x512432)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0xC), (eax));
                pc = 0x512438;
                continue;
            }
            0x512438 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x2AC));
                eax = eax.wrapping_sub(self.m.r32(ebx.wrapping_add(0x2AC)));
                fl_a = eax; fl_b = 0x19;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x512498; continue; }
                pc = 0x51244C;
                continue;
            }
            0x51244C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512451);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x512451); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512451);
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x51245D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                let addo = 0x26;
                edx = edx.wrapping_add(0x26);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x76F4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512486);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x512486); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512486);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                edi = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(ebx.wrapping_add(0x2AC), (eax));
                pc = 0x512498;
                continue;
            }
            0x512498 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5124C9; continue; }
                pc = 0x5124A1;
                continue;
            }
            0x5124A1 => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                edx = self.m.r32(ebx);
                ecx = ebx;
                if fl_a == fl_b { pc = 0x5124C2; continue; }
                pc = 0x5124AC;
                continue;
            }
            0x5124AC => {
                fl_a = eax; fl_b = 8;
                eax = eax.wrapping_sub(8);
                eax = self.m.r32(edx.wrapping_add(0x38));
                if fl_a == fl_b { pc = 0x5124BB; continue; }
                pc = 0x5124B4;
                continue;
            }
            0x5124B4 => {
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5124C7;
                continue;
            }
            0x5124BB => {
                { let v = 0x81; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5124C7;
                continue;
            }
            0x5124C2 => {
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x7F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5124C7;
                continue;
            }
            0x5124C7 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5124C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5124C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5124C9);
                pc = 0x5124C9;
                continue;
            }
            0x5124C9 => {
                esi = self.m.r32(esp.wrapping_add(0xC));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5124DA; continue; }
                pc = 0x5124D1;
                continue;
            }
            0x5124D1 => {
                fl_a = self.m.r32(edi); fl_b = 0xA;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5124DA;
                continue;
            }
            0x5124DA => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5124EF; continue; }
                pc = 0x5124E3;
                continue;
            }
            0x5124E3 => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                esi = eax;
                pc = 0x5124EF;
                continue;
            }
            0x5124EF => {
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51250A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5108d0(&mut r) { self.gen_bt.push(0x51250A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51250A);
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = 0xA;
                if fl_a != fl_b { pc = 0x512684; continue; }
                pc = 0x512515;
                continue;
            }
            0x512515 => {
                eax = self.m.r32(edi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51258A; continue; }
                pc = 0x51251C;
                continue;
            }
            0x51251C => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                esi = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = esi.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ecx = 1;
                fl_a = self.m.r32(esi.wrapping_add(0x40EC)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x51258A; continue; }
                pc = 0x512548;
                continue;
            }
            0x512548 => {
                fl_a = self.m.r32(edx.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x512555;
                continue;
            }
            0x512555 => {
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x512567; continue; }
                pc = 0x512561;
                continue;
            }
            0x512561 => {
                let addo = ecx;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(ecx)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x512567;
                continue;
            }
            0x512567 => {
                eax = self.m.r32(esi.wrapping_add(0x40EC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x512575;
                continue;
            }
            0x512575 => {
                ecx = eax.wrapping_sub(1);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5126F5; continue; }
                pc = 0x512580;
                continue;
            }
            0x512580 => {
                edx = self.m.r32(edx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x511409;
                continue;
            }
            0x51258A => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                esi = edx.wrapping_add(ecx.wrapping_mul(1));
                ecx = self.m.r32(esi.wrapping_add(0x40EC));
                ecx = ecx.wrapping_mul(eax);
                eax = 0x51EB851F;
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
                fl_a = self.m.r32(edi.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x5125D1;
                continue;
            }
            0x5125D1 => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5125E3; continue; }
                pc = 0x5125DD;
                continue;
            }
            0x5125DD => {
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x5125E3;
                continue;
            }
            0x5125E3 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x5125EB;
                continue;
            }
            0x5125EB => {
                ecx = self.m.r32(esi.wrapping_add(0x40EC));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x5125F9;
                continue;
            }
            0x5125F9 => {
                edx = ecx;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x512601; continue; }
                pc = 0x5125FF;
                continue;
            }
            0x5125FF => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x512601;
                continue;
            }
            0x512601 => {
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x512615; continue; }
                pc = 0x51260F;
                continue;
            }
            0x51260F => {
                let addo = ecx;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(ecx)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x512615;
                continue;
            }
            0x512615 => {
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x40E4)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x40E4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x40E4)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                esi = self.m.r32(ebx.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                esi = esi.wrapping_mul(0x9C);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x40EC), (edx));
                fl_a = self.m.r32(ebx.wrapping_add(0x184)); fl_b = 0;
                if fl_a == fl_b { pc = 0x512652; continue; }
                pc = 0x512648;
                continue;
            }
            0x512648 => {
                self.m.w32(ebx.wrapping_add(0x180), (0));
                pc = 0x512652;
                continue;
            }
            0x512652 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x51265A;
                continue;
            }
            0x51265A => {
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = self.m.r32(ebx.wrapping_add(0x100));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x6D;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x34), (eax));
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                pc = 0x51132E;
                continue;
            }
            0x512684 => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x51268F; continue; }
                pc = 0x512689;
                continue;
            }
            0x512689 => {
                let addo = esi;
                { let v = (self.m.r32(ebx.wrapping_add(0x3F8)).wrapping_add(esi)); self.m.w32(ebx.wrapping_add(0x3F8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x3F8)); fl_b = addo;
                pc = 0x51268F;
                continue;
            }
            0x51268F => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(0x45D8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x51269F;
                continue;
            }
            0x51269F => {
                edi = self.m.r32(edx.wrapping_add(0x5F0));
                eax = self.m.r32(edx.wrapping_add(0x24));
                edi = edi.wrapping_mul(esi);
                fl_a = (((self.m.r8(eax.wrapping_add(0xD94A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5126BA; continue; }
                pc = 0x5126B4;
                continue;
            }
            0x5126B4 => {
                let addo = edi;
                { let v = (self.m.r32(ebx.wrapping_add(0x188)).wrapping_add(edi)); self.m.w32(ebx.wrapping_add(0x188), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x188)); fl_b = addo;
                pc = 0x5126BA;
                continue;
            }
            0x5126BA => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x5126C2;
                continue;
            }
            0x5126C2 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                eax = eax.wrapping_mul(0x9C);
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                esi = eax.wrapping_add(ecx.wrapping_mul(1));
                eax = self.m.r32(esi.wrapping_add(0x40EC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x511EB6; continue; }
                pc = 0x5126ED;
                continue;
            }
            0x5126ED => {
                ecx = eax;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x5126F5; continue; }
                pc = 0x5126F3;
                continue;
            }
            0x5126F3 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5126F5;
                continue;
            }
            0x5126F5 => {
                edx = self.m.r32(edx.wrapping_add(0x24));
                pc = 0x511409;
                continue;
            }
            0x5126FD => {
                self.m.w32(ebx.wrapping_add(0x1A8), (0xFFFFFFFF));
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
            0x512710 => {
                self.m.w32(ebx.wrapping_add(0x1DC), (1));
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
            0x512723 => {
                self.m.w32(ebx.wrapping_add(0x1E0), (1));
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
            0x512736 => {
                self.m.w32(ebx.wrapping_add(0x1D4), (1));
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
            0x512749 => {
                self.m.w32(ebx.wrapping_add(0x1D8), (1));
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
            0x51275C => {
                self.m.w32(ebx.wrapping_add(0x330), (1));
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
            0x51276F => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512776);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b7f0(&mut r) { self.gen_bt.push(0x512776); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512776);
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
            0x51277F => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512786);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c010(&mut r) { self.gen_bt.push(0x512786); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512786);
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
            0x51278F => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x12A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x51279C;
                continue;
            }
            0x51279C => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x77;
                if fl_a != fl_b { pc = 0x5127B6; continue; }
                pc = 0x5127A4;
                continue;
            }
            0x5127A4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x29C)); fl_b = edx;
                if fl_a != fl_b { pc = 0x5127B6; continue; }
                pc = 0x5127AC;
                continue;
            }
            0x5127AC => {
                self.m.w32(ebx.wrapping_add(0x2A0), (1));
                pc = 0x5127B6;
                continue;
            }
            0x5127B6 => {
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x511EB6; continue; }
                pc = 0x5127C2;
                continue;
            }
            0x5127C2 => {
                eax = (self.m.r8(eax.wrapping_add(0x512E0C)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x512E04));
                continue;
            }
            0x5127D0 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x77; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5127DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5127DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5127DB);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x29C), (eax));
                self.m.w32(ebx.wrapping_add(0x2A0), (eax));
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
            0x5127F2 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x12A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x512827; continue; }
                pc = 0x5127FB;
                continue;
            }
            0x5127FB => {
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = edx;
                if fl_a != fl_b { pc = 0x512827; continue; }
                pc = 0x512803;
                continue;
            }
            0x512803 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x512816;
                continue;
            }
            0x512816 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x78;
                if fl_a == fl_b { pc = 0x512827; continue; }
                pc = 0x51281E;
                continue;
            }
            0x51281E => {
                fl_a = eax; fl_b = 0x7D;
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x512827;
                continue;
            }
            0x512827 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x511EB6; continue; }
                pc = 0x512836;
                continue;
            }
            0x512836 => {
                eax = (self.m.r8(eax.wrapping_add(0x512E54)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x512E34));
                continue;
            }
            0x512844 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r8(edx.wrapping_add(0xD926)) as u32);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                self.m.w32(ebx.wrapping_add(0x15C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512867);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x512867); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512867);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x90), (0));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD96E)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x510C8E; continue; }
                pc = 0x512884;
                continue;
            }
            0x512884 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51288B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x51288B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51288B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x510C8E; continue; }
                pc = 0x512893;
                continue;
            }
            0x512893 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51289E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51289E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51289E);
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
            0x5128A7 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD926)) as u32);
                eax = ebx;
                self.m.w32(ebx.wrapping_add(0x15C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5128C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x5128C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5128C1);
                fl_a = eax & eax; fl_b = 0;
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                ecx = ebx;
                if fl_a == 0 { pc = 0x5128D9; continue; }
                pc = 0x5128CC;
                continue;
            }
            0x5128CC => {
                { let v = 0x7E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5128D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5128D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5128D0);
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
            0x5128D9 => {
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5128DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5128DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5128DD);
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
            0x5128E6 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD926)) as u32);
                ecx = self.m.r32(ebx.wrapping_add(0x1E8));
                eax = self.m.r32(ebx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x15C), (edx));
                edx = self.m.r32(eax.wrapping_add(0x44));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51290D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51290D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51290D);
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x73; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512918);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x512918); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512918);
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
            0x512921 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD926)) as u32);
                eax = self.m.r32(ebx);
                self.m.w32(ebx.wrapping_add(0x15C), (edx));
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x73; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51293F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51293F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x51293F);
                eax = self.m.r32(esp.wrapping_add(0x20));
                let addo = 0xFFFF8000;
                eax = eax.wrapping_add(0xFFFF8000);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x6666;
                self.m.w32(ebx.wrapping_add(0x264), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51296E; continue; }
                pc = 0x51295A;
                continue;
            }
            0x51295A => {
                eax = 0x6666;
                self.m.w32(ebx.wrapping_add(0x264), (eax));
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
            0x51296E => {
                fl_a = eax; fl_b = 0x9999;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51297A; continue; }
                pc = 0x512975;
                continue;
            }
            0x512975 => {
                eax = 0x9999;
                pc = 0x51297A;
                continue;
            }
            0x51297A => {
                self.m.w32(ebx.wrapping_add(0x264), (eax));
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
            0x512989 => {
                self.m.w32(ebx.wrapping_add(0x29C), (0xFFFFFFFF));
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
            0x51299C => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x77; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(ebx.wrapping_add(0x29C), (1));
                self.m.w32(ebx.wrapping_add(0x2A0), (0));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5129BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5129BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x5129BB);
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
            0x5129C4 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD964)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x5129D7;
                continue;
            }
            0x5129D7 => {
                ecx = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x31;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x512A52; continue; }
                pc = 0x5129E2;
                continue;
            }
            0x5129E2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x258)); fl_b = 0;
                if fl_a == fl_b { pc = 0x512A52; continue; }
                pc = 0x5129EB;
                continue;
            }
            0x5129EB => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0xE8;
                ebx = ebx.wrapping_add(0xE8);
                fl_a = ebx; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x512A01;
                continue;
            }
            0x512A01 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x512A13;
                continue;
            }
            0x512A13 => {
                edi = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x512A1E;
                continue;
            }
            0x512A1E => {
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax);
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512A30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x512A30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512A30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x512A31;
                continue;
            }
            0x512A31 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512A49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x512A49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512A49);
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
            0x512A52 => {
                fl_a = ecx; fl_b = 0x181;
                esi = self.m.r32(ebx.wrapping_add(0x36C));
                self.m.w32(esp.wrapping_add(0x10), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x512B4F; continue; }
                pc = 0x512A68;
                continue;
            }
            0x512A68 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x512A9E; continue; }
                pc = 0x512A6C;
                continue;
            }
            0x512A6C => {
                fl_a = ecx; fl_b = 0x1CE;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5129EB; continue; }
                pc = 0x512A78;
                continue;
            }
            0x512A78 => {
                { let v = 0x710; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512A8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x512A8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512A8C);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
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
            0x512A9E => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2E8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x512AD4; continue; }
                pc = 0x512AA7;
                continue;
            }
            0x512AA7 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512AAE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565a80(&mut r) { self.gen_bt.push(0x512AAE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512AAE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x512AD4; continue; }
                pc = 0x512AB2;
                continue;
            }
            0x512AB2 => {
                edx = self.m.r32(ebx.wrapping_add(0x2E4));
                pc = 0x512AB8;
                continue;
            }
            0x512AB8 => {
                eax = self.m.r32(ebx.wrapping_add(0x2E0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512ACB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x512ACB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512ACB);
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
            0x512AD4 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x512B4F; continue; }
                pc = 0x512ADA;
                continue;
            }
            0x512ADA => {
                esi = self.m.r32(esi.wrapping_add(0x34));
                fl_a = esi; fl_b = 0xA;
                if fl_a == fl_b { pc = 0x512B2D; continue; }
                pc = 0x512AE2;
                continue;
            }
            0x512AE2 => {
                fl_a = esi; fl_b = 0x11;
                if fl_a != fl_b { pc = 0x512B4F; continue; }
                pc = 0x512AE7;
                continue;
            }
            0x512AE7 => {
                eax = self.m.r32(ebx.wrapping_add(0x2EC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x512B4F; continue; }
                pc = 0x512AF1;
                continue;
            }
            0x512AF1 => {
                ecx = (((self.m.r16(ebx.wrapping_add(0x2E6)) as u32) as u16 as i16 as i32) as u32);
                edx = (((self.m.r16(ebx.wrapping_add(0x2E2)) as u32) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512B07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f350(&mut r) { self.gen_bt.push(0x512B07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512B07);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x512B4F; continue; }
                pc = 0x512B0B;
                continue;
            }
            0x512B0B => {
                eax = self.m.r32(ebx.wrapping_add(0x2E4));
                ecx = self.m.r32(ebx.wrapping_add(0x2E0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512B24);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x512B24); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512B24);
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
            0x512B2D => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx.wrapping_add(0x2E4);
                eax = ebx.wrapping_add(0x2E0);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512B44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f510(&mut r) { self.gen_bt.push(0x512B44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512B44);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x512B4F; continue; }
                pc = 0x512B48;
                continue;
            }
            0x512B48 => {
                edx = self.m.r32(edi);
                pc = 0x512AB8;
                continue;
            }
            0x512B4F => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512B56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b2b0(&mut r) { self.gen_bt.push(0x512B56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512B56);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x512B6E; continue; }
                pc = 0x512B5A;
                continue;
            }
            0x512B5A => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512B65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f970(&mut r) { self.gen_bt.push(0x512B65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512B65);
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
            0x512B6E => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD964)) as u32)) & 0xFF); fl_b = ((1) & 0xFF);
                if fl_a <= fl_b { pc = 0x512BBC; continue; }
                pc = 0x512B7D;
                continue;
            }
            0x512B7D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512B82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b120(&mut r) { self.gen_bt.push(0x512B82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512B82);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x512BBC; continue; }
                pc = 0x512B86;
                continue;
            }
            0x512B86 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512B91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f970(&mut r) { self.gen_bt.push(0x512B91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512B91);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ecx; fl_b = 0x29;
                ecx = ecx.wrapping_sub(0x29);
                fl_a = ecx; fl_b = 0x2C;
                if fl_a >= fl_b { pc = 0x511EB6; continue; }
                pc = 0x512BA9;
                continue;
            }
            0x512BA9 => {
                self.m.w32(ebx.wrapping_add(0x250), (0));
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
            0x512BBC => {
                esi = ebx.wrapping_add(0xE8);
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x511EB6; continue; }
                pc = 0x512BD5;
                continue;
            }
            0x512BD5 => {
                edx = self.m.r32(ebx.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x511EB6; continue; }
                pc = 0x512BE7;
                continue;
            }
            0x512BE7 => {
                edi = self.m.r32(ebx.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x511EB6; continue; }
                pc = 0x512BF2;
                continue;
            }
            0x512BF2 => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax);
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512C04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x512C04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512C04);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x512A31;
                continue;
            }
            0x512C0A => {
                fl_a = self.m.r32(ebx.wrapping_add(0x208)); fl_b = edx;
                if fl_a == fl_b { pc = 0x511EB6; continue; }
                pc = 0x512C16;
                continue;
            }
            0x512C16 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x4628;
                ecx = ecx.wrapping_add(0x4628);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512C2C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522680(&mut r) { self.gen_bt.push(0x512C2C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x510B40, 0x512C2C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x208), (0));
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

    /// WA 0x512e80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_512e80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x512E80, 0);
        let mut pc = 0x512E80u32;
        loop {
            match pc {
            0x512E80 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x88));
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x84));
                self.m.w32(edx, (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x368));
                self.m.w32(ebp, (eax));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x512EB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x512EB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x512E80, 0x512EB2);
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x78;
                if fl_a != fl_b { pc = 0x512ED4; continue; }
                pc = 0x512EBA;
                continue;
            }
            0x512EBA => {
                fl_a = self.m.r32(esi.wrapping_add(0x224)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513254; continue; }
                pc = 0x512EC7;
                continue;
            }
            0x512EC7 => {
                { let v = (self.m.r32(edi) ^ 0x40000); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                edi = self.m.r32(esp);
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
            0x512ED4 => {
                fl_a = eax; fl_b = 0x66;
                if fl_a != fl_b { pc = 0x512F42; continue; }
                pc = 0x512ED9;
                continue;
            }
            0x512ED9 => {
                fl_a = self.m.r32(edi); fl_b = 0x89;
                if fl_a != fl_b { pc = 0x512F42; continue; }
                pc = 0x512EE1;
                continue;
            }
            0x512EE1 => {
                ecx = self.m.r32(esi.wrapping_add(0x1A8));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x334));
                eax = self.m.r32(esi.wrapping_add(0x1F4));
                self.m.w32(ebp, (eax));
                if fl_a == fl_b { pc = 0x512F42; continue; }
                pc = 0x512EF8;
                continue;
            }
            0x512EF8 => {
                eax = 0xFFFFAAAA;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1F0));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x1F0)));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx, (eax));
                ecx = self.m.r32(esi.wrapping_add(0x1F0));
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                edx = ecx;
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A9518));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A9518));
                edx = edx.wrapping_add(self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A9518)));
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(self.m.r32(esi.wrapping_add(0x334)));
                let addo = edx;
                { let v = (self.m.r32(ebp).wrapping_add(edx)); self.m.w32(ebp, v); }
                fl_a = self.m.r32(ebp); fl_b = addo;
                pc = 0x512F42;
                continue;
            }
            0x512F42 => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x71;
                if fl_a != fl_b { pc = 0x512F59; continue; }
                pc = 0x512F48;
                continue;
            }
            0x512F48 => {
                fl_a = self.m.r32(edi); fl_b = 0x8C;
                if fl_a != fl_b { pc = 0x512F59; continue; }
                pc = 0x512F50;
                continue;
            }
            0x512F50 => {
                eax = self.m.r32(esi.wrapping_add(0x1F4));
                self.m.w32(ebp, (eax));
                pc = 0x512F59;
                continue;
            }
            0x512F59 => {
                fl_a = self.m.r32(edi); fl_b = 0x1A8;
                if fl_a != fl_b { pc = 0x512F80; continue; }
                pc = 0x512F61;
                continue;
            }
            0x512F61 => {
                eax = self.m.r32(esi.wrapping_add(0x18C));
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x512F75; continue; }
                pc = 0x512F6E;
                continue;
            }
            0x512F6E => {
                ecx = eax.wrapping_add(eax.wrapping_mul(1));
                self.m.w32(ebx, (ecx));
                pc = 0x512F80;
                continue;
            }
            0x512F75 => {
                edx = 0x10000;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebx, (edx));
                pc = 0x512F80;
                continue;
            }
            0x512F80 => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = 0x204;
                eax = eax.wrapping_sub(0x204);
                if fl_a == fl_b { pc = 0x512F93; continue; }
                pc = 0x512F89;
                continue;
            }
            0x512F89 => {
                fl_a = eax; fl_b = 0x24;
                eax = eax.wrapping_sub(0x24);
                if fl_a == fl_b { pc = 0x512F93; continue; }
                pc = 0x512F8E;
                continue;
            }
            0x512F8E => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a != fl_b { pc = 0x512FB8; continue; }
                pc = 0x512F93;
                continue;
            }
            0x512F93 => {
                eax = self.m.r32(ebx);
                fl_a = eax; fl_b = 0x4000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x512FA3; continue; }
                pc = 0x512F9C;
                continue;
            }
            0x512F9C => {
                eax = 0x4000;
                pc = 0x512FAF;
                continue;
            }
            0x512FA3 => {
                fl_a = eax; fl_b = 0xC000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x512FAF; continue; }
                pc = 0x512FAA;
                continue;
            }
            0x512FAA => {
                eax = 0xC000;
                pc = 0x512FAF;
                continue;
            }
            0x512FAF => {
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x8000);
                self.m.w32(ebx, (eax));
                pc = 0x512FB8;
                continue;
            }
            0x512FB8 => {
                ecx = self.m.r32(edi);
                eax = ecx;
                fl_a = eax; fl_b = 0x18A;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x513086; continue; }
                pc = 0x512FC7;
                continue;
            }
            0x512FC7 => {
                if fl_a == fl_b { pc = 0x513100; continue; }
                pc = 0x512FCD;
                continue;
            }
            0x512FCD => {
                fl_a = eax; fl_b = 0x89;
                eax = eax.wrapping_sub(0x89);
                fl_a = eax; fl_b = 0xFE;
                if fl_a > fl_b { pc = 0x51311A; continue; }
                pc = 0x512FDD;
                continue;
            }
            0x512FDD => {
                edx = (self.m.r8(eax.wrapping_add(0x51326C)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51325C));
                continue;
            }
            0x512FEB => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x38;
                eax = self.m.r32(esi.wrapping_add(0x24C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513042; continue; }
                pc = 0x513000;
                continue;
            }
            0x513000 => {
                eax = eax.wrapping_mul(8).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_sub(3);
                fl_a = edx; fl_b = 2;
                if fl_a <= fl_b { pc = 0x513020; continue; }
                pc = 0x513012;
                continue;
            }
            0x513012 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 3;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(3);
                eax = edx;
                pc = 0x513020;
                continue;
            }
            0x513020 => {
                fl_a = eax; fl_b = 5;
                if fl_a != fl_b { pc = 0x51302F; continue; }
                pc = 0x513025;
                continue;
            }
            0x513025 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (ecx));
                pc = 0x51311A;
                continue;
            }
            0x51302F => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x51311A; continue; }
                pc = 0x513038;
                continue;
            }
            0x513038 => {
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (ecx));
                pc = 0x51311A;
                continue;
            }
            0x513042 => {
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_sub(2);
                fl_a = edx; fl_b = 2;
                if fl_a <= fl_b { pc = 0x513065; continue; }
                pc = 0x513057;
                continue;
            }
            0x513057 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 2;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(2);
                eax = edx;
                pc = 0x513065;
                continue;
            }
            0x513065 => {
                fl_a = eax; fl_b = 4;
                if fl_a != fl_b { pc = 0x513074; continue; }
                pc = 0x51306A;
                continue;
            }
            0x51306A => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (ecx));
                pc = 0x51311A;
                continue;
            }
            0x513074 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x51311A; continue; }
                pc = 0x51307D;
                continue;
            }
            0x51307D => {
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (ecx));
                pc = 0x51311A;
                continue;
            }
            0x513086 => {
                fl_a = eax; fl_b = 0x2AD;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5130A9; continue; }
                pc = 0x51308D;
                continue;
            }
            0x51308D => {
                if fl_a == fl_b { pc = 0x513100; continue; }
                pc = 0x51308F;
                continue;
            }
            0x51308F => {
                fl_a = eax; fl_b = 0x18D;
                eax = eax.wrapping_sub(0x18D);
                fl_a = eax; fl_b = 0xC2;
                if fl_a > fl_b { pc = 0x51311A; continue; }
                pc = 0x51309B;
                continue;
            }
            0x51309B => {
                eax = (self.m.r8(eax.wrapping_add(0x513374)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51336C));
                continue;
            }
            0x5130A9 => {
                fl_a = eax; fl_b = 0x80012D;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5130C5; continue; }
                pc = 0x5130B0;
                continue;
            }
            0x5130B0 => {
                if fl_a == fl_b { pc = 0x513100; continue; }
                pc = 0x5130B2;
                continue;
            }
            0x5130B2 => {
                fl_a = eax; fl_b = 0x2B0;
                eax = eax.wrapping_sub(0x2B0);
                if fl_a == fl_b { pc = 0x513100; continue; }
                pc = 0x5130B9;
                continue;
            }
            0x5130B9 => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x513100; continue; }
                pc = 0x5130BE;
                continue;
            }
            0x5130BE => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x513100; continue; }
                pc = 0x5130C3;
                continue;
            }
            0x5130C3 => {
                pc = 0x51311A;
                continue;
            }
            0x5130C5 => {
                fl_a = eax; fl_b = 0x8002B3;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5130F9; continue; }
                pc = 0x5130CC;
                continue;
            }
            0x5130CC => {
                if fl_a == fl_b { pc = 0x513100; continue; }
                pc = 0x5130CE;
                continue;
            }
            0x5130CE => {
                fl_a = eax; fl_b = 0x800130;
                eax = eax.wrapping_sub(0x800130);
                fl_a = eax; fl_b = 0xC7;
                if fl_a > fl_b { pc = 0x51311A; continue; }
                pc = 0x5130DA;
                continue;
            }
            0x5130DA => {
                edx = (self.m.r8(eax.wrapping_add(0x513444)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x513438));
                continue;
            }
            0x5130E8 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x5D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513100; continue; }
                pc = 0x5130F7;
                continue;
            }
            0x5130F7 => {
                pc = 0x51311A;
                continue;
            }
            0x5130F9 => {
                fl_a = eax; fl_b = 0x8002B6;
                if fl_a != fl_b { pc = 0x51311A; continue; }
                pc = 0x513100;
                continue;
            }
            0x513100 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1AC)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513115; continue; }
                pc = 0x513109;
                continue;
            }
            0x513109 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (ecx));
                fl_a = self.m.r32(esi.wrapping_add(0x1AC)); fl_b = 0;
                pc = 0x513115;
                continue;
            }
            0x513115 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51311A; continue; }
                pc = 0x513117;
                continue;
            }
            0x513117 => {
                let addo = 2;
                { let v = (self.m.r32(edi).wrapping_add(2)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                pc = 0x51311A;
                continue;
            }
            0x51311A => {
                fl_a = self.m.r32(edi); fl_b = 0x95;
                if fl_a != fl_b { pc = 0x513159; continue; }
                pc = 0x513122;
                continue;
            }
            0x513122 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ebp);
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = ecx;
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513152; continue; }
                pc = 0x513149;
                continue;
            }
            0x513149 => {
                edx = 4;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = edx;
                pc = 0x513152;
                continue;
            }
            0x513152 => {
                let addo = 0x95;
                eax = eax.wrapping_add(0x95);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi, (eax));
                pc = 0x513159;
                continue;
            }
            0x513159 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x513168; continue; }
                pc = 0x513162;
                continue;
            }
            0x513162 => {
                { let v = (self.m.r32(edi) ^ 0x40000); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                pc = 0x513168;
                continue;
            }
            0x513168 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                let addo = 0xFFFFFF8D;
                eax = eax.wrapping_add(0xFFFFFF8D);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xD;
                if fl_a > fl_b { pc = 0x513254; continue; }
                pc = 0x513177;
                continue;
            }
            0x513177 => {
                eax = (self.m.r8(eax.wrapping_add(0x51351C)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51350C));
                continue;
            }
            0x513185 => {
                ecx = self.m.r32(esi.wrapping_add(0x8C));
                ecx = ecx.wrapping_mul(self.m.r32(esi.wrapping_add(0x1A8)));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0xBE00;
                ecx = ecx.wrapping_sub(0xBE00);
                self.m.w32(ebx, (ecx));
                edi = self.m.r32(esp);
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
            0x5131A9 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 8;
                eax = self.m.r32(esi.wrapping_add(0x8C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513200; continue; }
                pc = 0x5131BE;
                continue;
            }
            0x5131BE => {
                let addo = 0xFFFF8000;
                eax = eax.wrapping_add(0xFFFF8000);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x6000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5131D6; continue; }
                pc = 0x5131CF;
                continue;
            }
            0x5131CF => {
                eax = 0x6000;
                pc = 0x5131E2;
                continue;
            }
            0x5131D6 => {
                fl_a = eax; fl_b = 0xA000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5131E2; continue; }
                pc = 0x5131DD;
                continue;
            }
            0x5131DD => {
                eax = 0xA000;
                pc = 0x5131E2;
                continue;
            }
            0x5131E2 => {
                let addo = 0xFFFFA000;
                eax = eax.wrapping_add(0xFFFFA000);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0x1A8)));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx, (eax));
                edi = self.m.r32(esp);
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
            0x513200 => {
                edx = self.m.r32(esi.wrapping_add(0x1A8));
                edx = edx.wrapping_mul(eax);
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                let addo = 0x8600;
                edx = edx.wrapping_add(0x8600);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebx, (edx));
                edi = self.m.r32(esp);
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
            0x51321E => {
                edi = self.m.r32(esi.wrapping_add(0x8C));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513230);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fcd60(&mut r) { self.gen_bt.push(0x513230); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x512E80, 0x513230);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x8150)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0x1A8)));
                self.m.w32(ebx, (eax));
                pc = 0x513254;
                continue;
            }
            0x513254 => {
                edi = self.m.r32(esp);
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

    /// WA 0x513530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513530, 0);
        let mut pc = 0x513530u32;
        loop {
            match pc {
            0x513530 => {
                ecx = self.m.r32(edx.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0xFC));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                edx = edx.wrapping_mul(0xBB8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                edx = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5135A8; continue; }
                pc = 0x513559;
                continue;
            }
            0x513559 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx.wrapping_add(0x4648);
                edi = eax.wrapping_add(0x453);
                pc = 0x513567;
                continue;
            }
            0x513567 => {
                eax = (((self.m.r8(edi) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x513595; continue; }
                pc = 0x51356E;
                continue;
            }
            0x51356E => {
                ecx = self.m.r32(esi.wrapping_add(0x4F8));
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x513595; continue; }
                pc = 0x513578;
                continue;
            }
            0x513578 => {
                eax = esi;
                pc = 0x513580;
                continue;
            }
            0x513580 => {
                fl_a = self.m.r32(eax); fl_b = 0x87;
                if fl_a == fl_b { pc = 0x51358B; continue; }
                pc = 0x513588;
                continue;
            }
            0x513588 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x51358B;
                continue;
            }
            0x51358B => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x513580; continue; }
                pc = 0x513595;
                continue;
            }
            0x513595 => {
                let addo = 0xBB8;
                edi = edi.wrapping_add(0xBB8);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x513567; continue; }
                pc = 0x5135A6;
                continue;
            }
            0x5135A6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5135A8;
                continue;
            }
            0x5135A8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = 1;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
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

    /// WA 0x5135c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5135c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5135C0, 0);
        let mut pc = 0x5135C0u32;
        loop {
            match pc {
            0x5135C0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6118EB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x3AC;
                esp = esp.wrapping_sub(0x3AC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3C4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                self.m.w32(esp.wrapping_add(0x14), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5135F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5135F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5135C0, 0x5135F9);
                esi = self.m.r32(ebp.wrapping_add(0x84));
                edi = self.m.r32(ebp.wrapping_add(0x88));
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = esp.wrapping_add(0x24);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51361A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x51361A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5135C0, 0x51361A);
                edx = self.m.r32(ebp.wrapping_add(0xFC));
                self.m.w32(esp.wrapping_add(0x30), (esi));
                esi = self.m.r32(ebp.wrapping_add(0x2C));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x34), (5));
                ebx = 1;
                pc = 0x513654;
                continue;
            }
            0x513650 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x513654;
                continue;
            }
            0x513654 => {
                eax = (self.m.r8(esi.wrapping_add(0x7E3F)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513663);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565960(&mut r) { self.gen_bt.push(0x513663); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5135C0, 0x513663);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x513679; continue; }
                pc = 0x513667;
                continue;
            }
            0x513667 => {
                fl_a = ebx; fl_b = 0x3E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51376F; continue; }
                pc = 0x513670;
                continue;
            }
            0x513670 => {
                fl_a = ebx; fl_b = 0x46;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51376F; continue; }
                pc = 0x513679;
                continue;
            }
            0x513679 => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x5E;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5136CB; continue; }
                pc = 0x51368B;
                continue;
            }
            0x51368B => {
                ecx = (self.m.r8(ecx.wrapping_add(0xD0BC)) as u32);
                edx = edx.wrapping_mul(0x51C);
                edi = self.m.r32(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x462C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x51376F; continue; }
                pc = 0x5136A9;
                continue;
            }
            0x5136A9 => {
                edx = esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x64DC);
                pc = 0x5136B0;
                continue;
            }
            0x5136B0 => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5136B9; continue; }
                pc = 0x5136B4;
                continue;
            }
            0x5136B4 => {
                fl_a = self.m.r32(edx); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5136CB; continue; }
                pc = 0x5136B9;
                continue;
            }
            0x5136B9 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x238;
                edx = edx.wrapping_add(0x238);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5136B0; continue; }
                pc = 0x5136C6;
                continue;
            }
            0x5136C6 => {
                pc = 0x51376F;
                continue;
            }
            0x5136CB => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x462C));
                ecx = ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4628);
                eax = eax.wrapping_mul(0x8E);
                ebp = eax.wrapping_add(ebx.wrapping_mul(1));
                fl_a = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x65F8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x513714; continue; }
                pc = 0x5136F6;
                continue;
            }
            0x5136F6 => {
                fl_a = self.m.r32(esi.wrapping_add(0x7234)); fl_b = 0;
                if fl_a == fl_b { pc = 0x513710; continue; }
                pc = 0x5136FF;
                continue;
            }
            0x5136FF => {
                fl_a = self.m.r32(esi.wrapping_add(0x7250)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513714; continue; }
                pc = 0x51370B;
                continue;
            }
            0x51370B => {
                fl_a = ebx; fl_b = 0x28;
                if fl_a == fl_b { pc = 0x513714; continue; }
                pc = 0x513710;
                continue;
            }
            0x513710 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x513754;
                continue;
            }
            0x513714 => {
                fl_a = self.m.r32(esi.wrapping_add(0x7250)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51374D; continue; }
                pc = 0x51371D;
                continue;
            }
            0x51371D => {
                fl_a = ebx; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x51374D; continue; }
                pc = 0x513722;
                continue;
            }
            0x513722 => {
                edx = self.m.r32(ecx.wrapping_sub(4));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513749; continue; }
                pc = 0x51372C;
                continue;
            }
            0x51372C => {
                eax = ecx.wrapping_sub(0x4A0);
                pc = 0x513732;
                continue;
            }
            0x513732 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51373A; continue; }
                pc = 0x513737;
                continue;
            }
            0x513737 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x51373A;
                continue;
            }
            0x51373A => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x513732; continue; }
                pc = 0x513744;
                continue;
            }
            0x513744 => {
                fl_a = edi; fl_b = 1;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51374D; continue; }
                pc = 0x513749;
                continue;
            }
            0x513749 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x513754;
                continue;
            }
            0x51374D => {
                eax = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x64DC));
                pc = 0x513754;
                continue;
            }
            0x513754 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x37;
                self.m.w32(esp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x40), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513763; continue; }
                pc = 0x51375F;
                continue;
            }
            0x51375F => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x513768; continue; }
                pc = 0x513763;
                continue;
            }
            0x513763 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x513768;
                continue;
            }
            0x513768 => {
                ebp = self.m.r32(esp.wrapping_add(0x3CC));
                pc = 0x51376F;
                continue;
            }
            0x51376F => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513650; continue; }
                pc = 0x51377B;
                continue;
            }
            0x51377B => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5137EA; continue; }
                pc = 0x513783;
                continue;
            }
            0x513783 => {
                esi = self.m.r32(esi.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6C8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513791);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x513791); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5135C0, 0x513791);
                edx = ebp.wrapping_add(0x2F0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xFFFFFFEC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5137A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x5137A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5135C0, 0x5137A6);
                { let v = 0x4DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5137B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5137B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5135C0, 0x5137B0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x4BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5137C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5137C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5135C0, 0x5137C2);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x3C4), (0));
                if fl_a == 0 { pc = 0x5137EA; continue; }
                pc = 0x5137D8;
                continue;
            }
            0x5137D8 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5137EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502490(&mut r) { self.gen_bt.push(0x5137EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5135C0, 0x5137EA);
                pc = 0x5137EA;
                continue;
            }
            0x5137EA => {
                ecx = self.m.r32(esp.wrapping_add(0x3BC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3B8;
                esp = esp.wrapping_add(0x3B8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x513810 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513810(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513810, 0);
        let mut pc = 0x513810u32;
        loop {
            match pc {
            0x513810 => {
                fl_a = esp; fl_b = 0x3AC;
                esp = esp.wrapping_sub(0x3AC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ebx = self.m.r32(esi.wrapping_add(0x84));
                ebp = self.m.r32(esi.wrapping_add(0x88));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0xA0000);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513842);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x513842); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513810, 0x513842);
                edx = self.m.r32(esi.wrapping_add(0x1A8));
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                eax = esi.wrapping_add(0x2F0);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                edx = eax.wrapping_add(1);
                pc = 0x513867;
                continue;
            }
            0x513867 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x513867; continue; }
                pc = 0x513870;
                continue;
            }
            0x513870 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax;
                eax = 0xAAAAAAAB;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (3 - 1)) & 1;
                edx = (edx >> (3 & 31));
                fl_a = edx; fl_b = 0;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                eax = edx;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5138B7; continue; }
                pc = 0x513889;
                continue;
            }
            0x513889 => {
                edi = eax;
                edi = edi.wrapping_mul(0x180000);
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                let addo = 0xFFDF0000;
                ebp = ebp.wrapping_add(0xFFDF0000);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                ebx = edx;
                pc = 0x5138A0;
                continue;
            }
            0x5138A0 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5138AC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547510(&mut r) { self.gen_bt.push(0x5138AC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513810, 0x5138AC);
                let addo = 0x180000;
                edi = edi.wrapping_add(0x180000);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5138A0; continue; }
                pc = 0x5138B7;
                continue;
            }
            0x5138B7 => {
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5138BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_513530(&mut r) { self.gen_bt.push(0x5138BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513810, 0x5138BE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51392F; continue; }
                pc = 0x5138C2;
                continue;
            }
            0x5138C2 => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5138E2; continue; }
                pc = 0x5138CC;
                continue;
            }
            0x5138CC => {
                ecx = 0x14;
                pc = 0x5138D1;
                continue;
            }
            0x5138D1 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x5138DC; continue; }
                pc = 0x5138D6;
                continue;
            }
            0x5138D6 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51392A; continue; }
                pc = 0x5138DC;
                continue;
            }
            0x5138DC => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5138D1; continue; }
                pc = 0x5138E2;
                continue;
            }
            0x5138E2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5138E4;
                continue;
            }
            0x5138E4 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5138FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5138FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513810, 0x5138FC);
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51392F; continue; }
                pc = 0x513903;
                continue;
            }
            0x513903 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51392F; continue; }
                pc = 0x51390A;
                continue;
            }
            0x51390A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD94D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x51392F; continue; }
                pc = 0x513919;
                continue;
            }
            0x513919 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51391F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5135c0(&mut r) { self.gen_bt.push(0x51391F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513810, 0x51391F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51393A; continue; }
                pc = 0x513923;
                continue;
            }
            0x513923 => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x513934;
                continue;
            }
            0x51392A => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                pc = 0x5138E4;
                continue;
            }
            0x51392F => {
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x513934;
                continue;
            }
            0x513934 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51393A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f6b0(&mut r) { self.gen_bt.push(0x51393A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513810, 0x51393A);
                pc = 0x51393A;
                continue;
            }
            0x51393A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513955; continue; }
                pc = 0x51394F;
                continue;
            }
            0x51394F => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x513955;
                continue;
            }
            0x513955 => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513966; continue; }
                pc = 0x513960;
                continue;
            }
            0x513960 => {
                self.m.w32(esi.wrapping_add(0x7E48), (edx));
                pc = 0x513966;
                continue;
            }
            0x513966 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3AC;
                esp = esp.wrapping_add(0x3AC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x513980 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513980(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513980, 0);
        let mut pc = 0x513980u32;
        loop {
            match pc {
            0x513980 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x1A8)); fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513996; continue; }
                pc = 0x51398A;
                continue;
            }
            0x51398A => {
                self.m.w32(eax.wrapping_add(0x228), (0xFFFC8000));
                pc = 0x5139A0;
                continue;
            }
            0x513996 => {
                self.m.w32(eax.wrapping_add(0x228), (0x38000));
                pc = 0x5139A0;
                continue;
            }
            0x5139A0 => {
                edx = self.m.r32(eax.wrapping_add(0x228));
                self.m.w32(eax.wrapping_add(0x22C), (ecx));
                self.m.w32(eax.wrapping_add(0x230), (ecx));
                self.m.w32(eax.wrapping_add(0x234), (ecx));
                self.m.w32(eax.wrapping_add(0x238), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x224), (edx));
                edx = self.m.r32(ecx.wrapping_add(0x510));
                ecx = (self.m.r8(edx.wrapping_add(0x7098)) as u32);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x220), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5139e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5139e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5139E0, 0);
        let mut pc = 0x5139E0u32;
        loop {
            match pc {
            0x5139E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x158));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x513A0F; continue; }
                pc = 0x5139F5;
                continue;
            }
            0x5139F5 => {
                ecx = self.m.r32(eax.wrapping_add(0x3008));
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x513A07; continue; }
                pc = 0x513A03;
                continue;
            }
            0x513A03 => {
                eax = ecx;
                pc = 0x513A16;
                continue;
            }
            0x513A07 => {
                eax = self.m.r32(eax.wrapping_add(0x3004));
                pc = 0x513A16;
                continue;
            }
            0x513A0F => {
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000));
                pc = 0x513A16;
                continue;
            }
            0x513A16 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = eax.wrapping_mul(4).wrapping_add(0xD0001);
                self.m.w32(ecx, (eax));
                eax = self.m.r32(esi.wrapping_add(0x224));
                edx = eax.wrapping_mul(8);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = 0x38000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513A3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x513A3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5139E0, 0x513A3F);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(0x224));
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(ecx, (eax));
                eax = esi.wrapping_mul(8);
                { let v = 0x38000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx, (0x30000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513A6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x513A6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5139E0, 0x513A6B);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(ecx, (eax));
                self.m.w32(edx, (0x100000));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x513a90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513a90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513A90, 0);
        let mut pc = 0x513A90u32;
        loop {
            match pc {
            0x513A90 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x78;
                if fl_a != fl_b { pc = 0x513B33; continue; }
                pc = 0x513A9D;
                continue;
            }
            0x513A9D => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x88));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x84));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513ACC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5139e0(&mut r) { self.gen_bt.push(0x513ACC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513A90, 0x513ACC);
                fl_a = self.m.r32(esi.wrapping_add(0x224)); fl_b = 0;
                eax = 0xAB;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x513ADF; continue; }
                pc = 0x513ADA;
                continue;
            }
            0x513ADA => {
                eax = 0x400AB;
                pc = 0x513ADF;
                continue;
            }
            0x513ADF => {
                edx = self.m.r32(esi.wrapping_add(0x22C));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edx.wrapping_add(0x524));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513B07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x513B07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513A90, 0x513B07);
                eax = self.m.r32(esi.wrapping_add(0x230));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xAC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(ebx.wrapping_mul(1));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513B30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x513B30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513A90, 0x513B30);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x513B33;
                continue;
            }
            0x513B33 => {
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

    /// WA 0x513b40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513b40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513B40, 0);
        let mut pc = 0x513B40u32;
        loop {
            match pc {
            0x513B40 => {
                eax = self.m.r32(edi.wrapping_add(0x3A8));
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x513BA0; continue; }
                pc = 0x513B4B;
                continue;
            }
            0x513B4B => {
                esi = self.m.r32(edi.wrapping_add(0x22C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x513B97; continue; }
                pc = 0x513B55;
                continue;
            }
            0x513B55 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = esi;
                if fl_a == fl_b { pc = 0x513B8B; continue; }
                pc = 0x513B5D;
                continue;
            }
            0x513B5D => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x513B8B; continue; }
                pc = 0x513B61;
                continue;
            }
            0x513B61 => {
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x513B80; continue; }
                pc = 0x513B68;
                continue;
            }
            0x513B68 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                edx = eax;
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513B78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x513B78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513B40, 0x513B78);
                self.m.w32(edi.wrapping_add(0x3A8), (esi));
                pc = 0x513BC5;
                continue;
            }
            0x513B80 => {
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513B8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x513B8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513B40, 0x513B8B);
                pc = 0x513B8B;
                continue;
            }
            0x513B8B => {
                self.m.w32(edi.wrapping_add(0x3A8), (0));
                pc = 0x513BC5;
                continue;
            }
            0x513B97 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513B9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x513B9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513B40, 0x513B9E);
                pc = 0x513BC5;
                continue;
            }
            0x513BA0 => {
                eax = self.m.r32(edi.wrapping_add(0x22C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x513BC5; continue; }
                pc = 0x513BAA;
                continue;
            }
            0x513BAA => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = 0x10025; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513BBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x513BBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513B40, 0x513BBF);
                self.m.w32(edi.wrapping_add(0x3A8), (eax));
                pc = 0x513BC5;
                continue;
            }
            0x513BC5 => {
                eax = self.m.r32(edi.wrapping_add(0x3AC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x513C24; continue; }
                pc = 0x513BCF;
                continue;
            }
            0x513BCF => {
                esi = self.m.r32(edi.wrapping_add(0x230));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x513C1B; continue; }
                pc = 0x513BD9;
                continue;
            }
            0x513BD9 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = esi;
                if fl_a == fl_b { pc = 0x513C0F; continue; }
                pc = 0x513BE1;
                continue;
            }
            0x513BE1 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x513C0F; continue; }
                pc = 0x513BE5;
                continue;
            }
            0x513BE5 => {
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x513C04; continue; }
                pc = 0x513BEC;
                continue;
            }
            0x513BEC => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                edx = eax;
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513BFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x513BFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513B40, 0x513BFC);
                self.m.w32(edi.wrapping_add(0x3AC), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x513C04 => {
                ecx = self.m.r32(ecx.wrapping_add(8));
                edx = self.m.r32(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x28));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513C0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x513C0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513B40, 0x513C0F);
                pc = 0x513C0F;
                continue;
            }
            0x513C0F => {
                self.m.w32(edi.wrapping_add(0x3AC), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x513C1B => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513C22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x513C22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513B40, 0x513C22);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x513C24 => {
                eax = self.m.r32(edi.wrapping_add(0x230));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x513C49; continue; }
                pc = 0x513C2E;
                continue;
            }
            0x513C2E => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = 0x10024; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513C43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x513C43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513B40, 0x513C43);
                self.m.w32(edi.wrapping_add(0x3AC), (eax));
                pc = 0x513C49;
                continue;
            }
            0x513C49 => {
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

    /// WA 0x513c50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513c50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513C50, 0);
        let mut pc = 0x513C50u32;
        loop {
            match pc {
            0x513C50 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513C6A; continue; }
                pc = 0x513C5E;
                continue;
            }
            0x513C5E => {
                self.m.w32(esi.wrapping_add(0x228), (0xFFFC8000));
                pc = 0x513C74;
                continue;
            }
            0x513C6A => {
                self.m.w32(esi.wrapping_add(0x228), (0x38000));
                pc = 0x513C74;
                continue;
            }
            0x513C74 => {
                eax = self.m.r32(esi.wrapping_add(0x228));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x224);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513C8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x513C8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513C50, 0x513C8C);
                eax = self.m.r32(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x513CA5; continue; }
                pc = 0x513C9A;
                continue;
            }
            0x513C9A => {
                edi = eax.wrapping_sub(0x8000);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                pc = 0x513CA7;
                continue;
            }
            0x513CA5 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x513CA7;
                continue;
            }
            0x513CA7 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513CB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x513CB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513C50, 0x513CB4);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = 0xAA;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513CC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x513CC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513C50, 0x513CC9);
                fl_a = self.m.r32(esi.wrapping_add(0x1C0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x513D57; continue; }
                pc = 0x513CD6;
                continue;
            }
            0x513CD6 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x510));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7098)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x513D0D; continue; }
                pc = 0x513CE8;
                continue;
            }
            0x513CE8 => {
                ecx = self.m.r32(esi.wrapping_add(0x230));
                let addo = self.m.r32(esi.wrapping_add(0x22C));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x22C)));
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x220)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x220), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x220)); fl_b = addo;
                pc = 0x513D57;
                continue;
            }
            0x513D0D => {
                edi = self.m.r32(esi.wrapping_add(0x220));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x513D57; continue; }
                pc = 0x513D17;
                continue;
            }
            0x513D17 => {
                ecx = self.m.r32(esi.wrapping_add(0x230));
                let addo = self.m.r32(esi.wrapping_add(0x22C));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x22C)));
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = edi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x220), (eax));
                if (fl_a as i32) > 0 { pc = 0x513D57; continue; }
                pc = 0x513D42;
                continue;
            }
            0x513D42 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513D4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x513D4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513C50, 0x513D4D);
                self.m.w32(esi.wrapping_add(0x220), (0));
                pc = 0x513D57;
                continue;
            }
            0x513D57 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x22C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x1999;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513D6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x513D6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513C50, 0x513D6A);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x230;
                esi = esi.wrapping_add(0x230);
                fl_a = esi; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x1999;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513D7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a90(&mut r) { self.gen_bt.push(0x513D7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513C50, 0x513D7D);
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

    /// WA 0x513d90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513d90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513D90, 0);
        let mut pc = 0x513D90u32;
        loop {
            match pc {
            0x513D90 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(ecx.wrapping_add(0x22C));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(esi.wrapping_add(0x1E0));
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x1DC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if fl_a == fl_b { pc = 0x513E08; continue; }
                pc = 0x513DC6;
                continue;
            }
            0x513DC6 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esi.wrapping_add(0x1A8), (eax));
                eax = ecx;
                fl_a = edx & edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                if fl_a == 0 { pc = 0x513DDF; continue; }
                pc = 0x513DD5;
                continue;
            }
            0x513DD5 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = eax;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                pc = 0x513DE5;
                continue;
            }
            0x513DDF => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edi = eax;
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                pc = 0x513DE5;
                continue;
            }
            0x513DE5 => {
                eax = self.m.r32(esi.wrapping_add(0x22C));
                let addo = 0x4CCC;
                eax = eax.wrapping_add(0x4CCC);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x513DF6; continue; }
                pc = 0x513DF2;
                continue;
            }
            0x513DF2 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x513E02;
                continue;
            }
            0x513DF6 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x513E02; continue; }
                pc = 0x513DFD;
                continue;
            }
            0x513DFD => {
                eax = 0x10000;
                pc = 0x513E02;
                continue;
            }
            0x513E02 => {
                self.m.w32(esi.wrapping_add(0x22C), (eax));
                pc = 0x513E08;
                continue;
            }
            0x513E08 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1D4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x513E37; continue; }
                pc = 0x513E10;
                continue;
            }
            0x513E10 => {
                eax = self.m.r32(esi.wrapping_add(0x230));
                let addo = 0x4CCC;
                eax = eax.wrapping_add(0x4CCC);
                fl_a = eax; fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x513E21; continue; }
                pc = 0x513E1D;
                continue;
            }
            0x513E1D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x513E2D;
                continue;
            }
            0x513E21 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x513E2D; continue; }
                pc = 0x513E28;
                continue;
            }
            0x513E28 => {
                eax = 0x10000;
                pc = 0x513E2D;
                continue;
            }
            0x513E2D => {
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                self.m.w32(esi.wrapping_add(0x230), (eax));
                ebx = ecx;
                pc = 0x513E37;
                continue;
            }
            0x513E37 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x44));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513E44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x513E44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513D90, 0x513E44);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD980));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x90));
                edi = self.m.r32(esi.wrapping_add(0x94));
                if fl_a == 0 { pc = 0x513E9C; continue; }
                pc = 0x513E60;
                continue;
            }
            0x513E60 => {
                edx = eax;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513E6C; continue; }
                pc = 0x513E68;
                continue;
            }
            0x513E68 => {
                ecx = edx;
                pc = 0x513E72;
                continue;
            }
            0x513E6C => {
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x513E72; continue; }
                pc = 0x513E70;
                continue;
            }
            0x513E70 => {
                ecx = eax;
                pc = 0x513E72;
                continue;
            }
            0x513E72 => {
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513E87; continue; }
                pc = 0x513E76;
                continue;
            }
            0x513E76 => {
                eax = edx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x94), (eax));
                self.m.w32(esi.wrapping_add(0x90), (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x513E87 => {
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x513E8D; continue; }
                pc = 0x513E8B;
                continue;
            }
            0x513E8B => {
                eax = edi;
                pc = 0x513E8D;
                continue;
            }
            0x513E8D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x94), (eax));
                self.m.w32(esi.wrapping_add(0x90), (ecx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x513E9C => {
                self.m.w32(esi.wrapping_add(0x94), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x90), (ecx));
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

    /// WA 0x513eb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513eb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513EB0, 0);
        let mut pc = 0x513EB0u32;
        loop {
            match pc {
            0x513EB0 => {
                eax = self.m.r32(ecx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(edx.wrapping_add(0x22C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x1D8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0x1D4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ecx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = esi & eax;
                fl_a = esi; fl_b = 0;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                edi = edi & eax;
                fl_a = edi; fl_b = 0;
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                edi = self.m.r32(ecx.wrapping_add(0x1DC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x1E0));
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = esi & eax;
                fl_a = esi; fl_b = 0;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                edi = edi & eax;
                fl_a = edi; fl_b = 0;
                eax = self.m.r32(edx.wrapping_add(0x44));
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513EFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x513EFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513EB0, 0x513EFD);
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

    /// WA 0x513f00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513f00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513F00, 0);
        let mut pc = 0x513F00u32;
        loop {
            match pc {
            0x513F00 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x1E0));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1DC));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x1DC)));
                self.m.w32(esi.wrapping_add(0x2D8), (0));
                if fl_a == fl_b { pc = 0x513F3A; continue; }
                pc = 0x513F19;
                continue;
            }
            0x513F19 => {
                edx = self.m.r32(esi);
                eax = eax.wrapping_mul(0x1999);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x44));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513F30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x513F30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513F00, 0x513F30);
                self.m.w32(esi.wrapping_add(0x2D8), (1));
                pc = 0x513F3A;
                continue;
            }
            0x513F3A => {
                fl_a = self.m.r32(esi.wrapping_add(0x1D4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x513F59; continue; }
                pc = 0x513F43;
                continue;
            }
            0x513F43 => {
                ecx = self.m.r32(esi.wrapping_add(0xC8));
                fl_a = ecx; fl_b = 0x40000;
                ecx = ecx.wrapping_sub(0x40000);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513F57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500d00(&mut r) { self.gen_bt.push(0x513F57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513F00, 0x513F57);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x513F59 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1D8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x513F82; continue; }
                pc = 0x513F62;
                continue;
            }
            0x513F62 => {
                edx = self.m.r32(esi.wrapping_add(0x260));
                eax = self.m.r32(esi.wrapping_add(0xC8));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513F82; continue; }
                pc = 0x513F75;
                continue;
            }
            0x513F75 => {
                let addo = 0x40000;
                eax = eax.wrapping_add(0x40000);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513F82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500d00(&mut r) { self.gen_bt.push(0x513F82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513F00, 0x513F82);
                pc = 0x513F82;
                continue;
            }
            0x513F82 => {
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

    /// WA 0x513f90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513f90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513F90, 0);
        let mut pc = 0x513F90u32;
        loop {
            match pc {
            0x513F90 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(eax.wrapping_add(0x3E4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x513FB7; continue; }
                pc = 0x513F9A;
                continue;
            }
            0x513F9A => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x8150));
                ecx = self.m.r32(eax.wrapping_add(0xC8));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513FB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500d00(&mut r) { self.gen_bt.push(0x513FB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513F90, 0x513FB5);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x513FB7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x3E8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x513FE5; continue; }
                pc = 0x513FC0;
                continue;
            }
            0x513FC0 => {
                edx = self.m.r32(eax.wrapping_add(0x260));
                ecx = self.m.r32(eax.wrapping_add(0xC8));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x513FE5; continue; }
                pc = 0x513FD3;
                continue;
            }
            0x513FD3 => {
                edx = self.m.r32(eax.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x8150));
                ecx = ecx.wrapping_add(edx.wrapping_mul(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x513FE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500d00(&mut r) { self.gen_bt.push(0x513FE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513F90, 0x513FE5);
                pc = 0x513FE5;
                continue;
            }
            0x513FE5 => {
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

    /// WA 0x513ff0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_513ff0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x513FF0, 0);
        let mut pc = 0x513FF0u32;
        loop {
            match pc {
            0x513FF0 => {
                eax = self.m.r32(esi.wrapping_add(0x1E0));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1DC));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x1DC)));
                self.m.w32(esi.wrapping_add(0x2D8), (0));
                if fl_a == fl_b { pc = 0x514026; continue; }
                pc = 0x514008;
                continue;
            }
            0x514008 => {
                edx = self.m.r32(esi);
                eax = eax.wrapping_mul(0xCCC);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x44));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51401C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51401C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x513FF0, 0x51401C);
                self.m.w32(esi.wrapping_add(0x2D8), (1));
                pc = 0x514026;
                continue;
            }
            0x514026 => {
                fl_a = self.m.r32(esi.wrapping_add(0x1D4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51403A; continue; }
                pc = 0x51402F;
                continue;
            }
            0x51402F => {
                let addo = 0xFFFFF334;
                { let v = (self.m.r32(esi.wrapping_add(0x1E8)).wrapping_add(0xFFFFF334)); self.m.w32(esi.wrapping_add(0x1E8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1E8)); fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51403A => {
                fl_a = self.m.r32(esi.wrapping_add(0x1D8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51404D; continue; }
                pc = 0x514043;
                continue;
            }
            0x514043 => {
                let addo = 0xCCC;
                { let v = (self.m.r32(esi.wrapping_add(0x1E8)).wrapping_add(0xCCC)); self.m.w32(esi.wrapping_add(0x1E8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1E8)); fl_b = addo;
                pc = 0x51404D;
                continue;
            }
            0x51404D => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
