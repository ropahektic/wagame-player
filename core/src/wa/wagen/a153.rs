//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x54c280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54c280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54C280, 0);
        let mut pc = 0x54C280u32;
        loop {
            match pc {
            0x54C280 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x77C0));
                ebp = self.m.r32(esi.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = ebp;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x18)));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                edi = edi ^ edx;
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                eax = ecx;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x1C));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x1C)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x18)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54C2BA)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54C2C6; continue; }
                pc = 0x54C2C2;
                continue;
            }
            0x54C2C2 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54C2D4;
                continue;
            }
            0x54C2C6 => {
                fl_a = eax; fl_b = 0x10000;
                edi = 0x10000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54C2D4; continue; }
                pc = 0x54C2D2;
                continue;
            }
            0x54C2D2 => {
                edi = eax;
                pc = 0x54C2D4;
                continue;
            }
            0x54C2D4 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                edi = edi.wrapping_mul(0xFFFFFC18);
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                eax = self.m.r32(esi.wrapping_add(0x14));
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x18)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54C2F3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54C2FF; continue; }
                pc = 0x54C2FB;
                continue;
            }
            0x54C2FB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54C30B;
                continue;
            }
            0x54C2FF => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54C30B; continue; }
                pc = 0x54C306;
                continue;
            }
            0x54C306 => {
                eax = 0x10000;
                pc = 0x54C30B;
                continue;
            }
            0x54C30B => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_mul(0xFFFFFC18);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                ecx = 0x64;
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(0xD0));
                ecx = ecx.wrapping_sub(self.m.r32(edx.wrapping_add(0xD0)));
                eax = 0x51EB851F;
                edx = ecx;
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xA);
                edx = edx.wrapping_mul(self.m.r32(esi.wrapping_add(0x38)));
                esi = self.m.r32(esi.wrapping_add(0xC));
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                esi = esi.wrapping_mul(0xFFFF0000);
                edx = ecx;
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                ebx = ebx.wrapping_sub(self.m.r32(esp.wrapping_add(0x1C)));
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xA);
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                ecx = ecx.wrapping_mul(eax);
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                eax = eax.wrapping_mul(0xE6);
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x54c3b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54c3b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54C3B0, 0);
        let mut pc = 0x54C3B0u32;
        loop {
            match pc {
            0x54C3B0 => {
                fl_a = esp; fl_b = 0x448;
                esp = esp.wrapping_sub(0x448);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x450));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x24E4)); fl_b = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (0x80000));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x54C3EA; continue; }
                pc = 0x54C3DB;
                continue;
            }
            0x54C3DB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x448;
                esp = esp.wrapping_add(0x448);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54C3EA => {
                edx = self.m.r32(esp.wrapping_add(0x464));
                ebp = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0xC8));
                edi = edx;
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(ebp.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                esi = ebp.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C413);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x54C413); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C3B0, 0x54C413);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54C3DB; continue; }
                pc = 0x54C417;
                continue;
            }
            0x54C417 => {
                eax = self.m.r32(edi.wrapping_add(0x54));
                ecx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(edi.wrapping_add(0xF0));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                if fl_a == fl_b { pc = 0x54C436; continue; }
                pc = 0x54C431;
                continue;
            }
            0x54C431 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x54C44D; continue; }
                pc = 0x54C436;
                continue;
            }
            0x54C436 => {
                eax = self.m.r32(edi.wrapping_add(0x118));
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0xF8)));
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x28), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                pc = 0x54C44D;
                continue;
            }
            0x54C44D => {
                esi = self.m.r32(edi.wrapping_add(0xF0));
                ecx = self.m.r32(edi.wrapping_add(0x7C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(ebp.wrapping_add(0x528));
                fl_a = esi; fl_b = 2;
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
                edi = self.m.r32(edi.wrapping_add(0x84));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x5C), (edx));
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
                { let p = (eax as i32 as i64) * (self.m.r32(ebp.wrapping_add(0x230)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                { let p = (eax as i32 as i64) * (self.m.r32(ebp.wrapping_add(0x22C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = 1;
                self.m.w32(esp.wrapping_add(0x50), (eax));
                if fl_a == fl_b { pc = 0x54C4C2; continue; }
                pc = 0x54C4BD;
                continue;
            }
            0x54C4BD => {
                fl_a = esi; fl_b = 3;
                if fl_a != fl_b { pc = 0x54C4CA; continue; }
                pc = 0x54C4C2;
                continue;
            }
            0x54C4C2 => {
                self.m.w32(esp.wrapping_add(0x40), (0xFFD80000));
                pc = 0x54C4CA;
                continue;
            }
            0x54C4CA => {
                eax = esp.wrapping_add(0x34);
                ecx = esp.wrapping_add(0x18);
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C4D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed20(&mut r) { self.gen_bt.push(0x54C4D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C3B0, 0x54C4D9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54C3DB; continue; }
                pc = 0x54C4E1;
                continue;
            }
            0x54C4E1 => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x54C4E5;
                continue;
            }
            0x54C4E5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x54C82D; continue; }
                pc = 0x54C4EF;
                continue;
            }
            0x54C4EF => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = esp.wrapping_add(0xC0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C50A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54C50A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C3B0, 0x54C50A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54C82D; continue; }
                pc = 0x54C512;
                continue;
            }
            0x54C512 => {
                eax = self.m.r32(esp.wrapping_add(0xC0));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xC8));
                if fl_a == fl_b { pc = 0x54C82D; continue; }
                pc = 0x54C525;
                continue;
            }
            0x54C525 => {
                ecx = self.m.r32(esi.wrapping_add(0x84));
                esi = self.m.r32(esi.wrapping_add(0x88));
                let addo = self.m.r32(esp.wrapping_add(0x40));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x40)));
                fl_a = esi; fl_b = addo;
                eax = 0x66666667;
                self.m.w32(esp.wrapping_add(0x58), (esi));
                esi = self.m.r32(ebx.wrapping_add(0x24E4));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54C569; continue; }
                pc = 0x54C55D;
                continue;
            }
            0x54C55D => {
                self.m.w32(esp.wrapping_add(0x2C), (1));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x54C569;
                continue;
            }
            0x54C569 => {
                eax = self.m.r32(ebx.wrapping_add(0x2948));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x2948), (eax));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x54C585)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54C82D; continue; }
                pc = 0x54C593;
                continue;
            }
            0x54C593 => {
                ebp = ebx.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x20E4);
                pc = 0x54C59A;
                continue;
            }
            0x54C59A => {
                eax = self.m.r32(esp.wrapping_add(0x38));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x38), (eax));
                if fl_a == 0 { pc = 0x54C5AF; continue; }
                pc = 0x54C5A9;
                continue;
            }
            0x54C5A9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C5AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564730(&mut r) { self.gen_bt.push(0x54C5AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C3B0, 0x54C5AF);
                pc = 0x54C5AF;
                continue;
            }
            0x54C5AF => {
                ecx = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                edi = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(esi.wrapping_add(0x84));
                eax = self.m.r32(esi.wrapping_add(0x88));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x58), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C5DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54C5DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C3B0, 0x54C5DD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54C80B; continue; }
                pc = 0x54C5E5;
                continue;
            }
            0x54C5E5 => {
                eax = self.m.r32(esp.wrapping_add(0x468));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x46C));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54C79D; continue; }
                pc = 0x54C5FD;
                continue;
            }
            0x54C5FD => {
                ecx = self.m.r32(esp.wrapping_add(0x470));
                eax = eax.wrapping_mul(0x32);
                ecx = ecx.wrapping_mul(0x32);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                pc = 0x54C624;
                continue;
            }
            0x54C620 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x54C624;
                continue;
            }
            0x54C624 => {
                edi = self.m.r32(esp.wrapping_add(0x474));
                edx = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x58));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x64));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x5C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x58));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x484));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x90);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C673);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54bfd0(&mut r) { self.gen_bt.push(0x54C673); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C3B0, 0x54C673);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54C779; continue; }
                pc = 0x54C67B;
                continue;
            }
            0x54C67B => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x54C6AE; continue; }
                pc = 0x54C67F;
                continue;
            }
            0x54C67F => {
                ecx = self.m.r32(esp.wrapping_add(0x88));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x30)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x4CCC;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54C779; continue; }
                pc = 0x54C6AE;
                continue;
            }
            0x54C6AE => {
                ecx = self.m.r32(esp.wrapping_add(0xA0));
                edi = self.m.r32(esp.wrapping_add(0x98));
                eax = ecx;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x9C));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x94));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x94)));
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x200000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54C6F5; continue; }
                pc = 0x54C6E4;
                continue;
            }
            0x54C6E4 => {
                eax = self.m.r32(esp.wrapping_add(0x68));
                fl_a = self.m.r32(eax.wrapping_add(0x1CC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54C779; continue; }
                pc = 0x54C6F5;
                continue;
            }
            0x54C6F5 => {
                fl_a = self.m.r32(esp.wrapping_add(0x5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54C73B; continue; }
                pc = 0x54C6FC;
                continue;
            }
            0x54C6FC => {
                esi = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54C731; continue; }
                pc = 0x54C707;
                continue;
            }
            0x54C707 => {
                edx = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                eax = self.m.r32(esp.wrapping_add(0x9C));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x48), (eax));
                eax = ecx;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x48));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54C779; continue; }
                pc = 0x54C731;
                continue;
            }
            0x54C731 => {
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54C779; continue; }
                pc = 0x54C73B;
                continue;
            }
            0x54C73B => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54C759; continue; }
                pc = 0x54C742;
                continue;
            }
            0x54C742 => {
                eax = self.m.r32(esp.wrapping_add(0x460));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x64);
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C755);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a8f0(&mut r) { self.gen_bt.push(0x54C755); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C3B0, 0x54C755);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54C774; continue; }
                pc = 0x54C759;
                continue;
            }
            0x54C759 => {
                eax = self.m.r32(esp.wrapping_add(0x460));
                ecx = 0x18;
                esi = esp.wrapping_add(0x60);
                edi = eax;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(0x5C), (ecx));
                pc = 0x54C774;
                continue;
            }
            0x54C774 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x54C779;
                continue;
            }
            0x54C779 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                let addo = self.m.r32(esp.wrapping_add(0x470));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x470)));
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x24));
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x46C));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54C620; continue; }
                pc = 0x54C79D;
                continue;
            }
            0x54C79D => {
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x34));
                edi = self.m.r32(esp.wrapping_add(0x54));
                self.m.w32(eax.wrapping_add(0x34), (2));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C7DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x54C7DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C3B0, 0x54C7DC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54C7FE; continue; }
                pc = 0x54C7E0;
                continue;
            }
            0x54C7E0 => {
                fl_a = self.m.r32(esi.wrapping_add(0xAC)); fl_b = eax;
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x84), (edi));
                self.m.w32(esi.wrapping_add(0x88), (edx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54C7FE; continue; }
                pc = 0x54C7F8;
                continue;
            }
            0x54C7F8 => {
                self.m.w32(esi.wrapping_add(0xAC), (eax));
                pc = 0x54C7FE;
                continue;
            }
            0x54C7FE => {
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0x34), (ecx));
                pc = 0x54C80B;
                continue;
            }
            0x54C80B => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ebp = ebp.wrapping_add(ecx);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x24E4));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54C59A; continue; }
                pc = 0x54C82D;
                continue;
            }
            0x54C82D => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54C840;
                continue;
            }
            0x54C840 => {
                ecx = self.m.r32(esp.wrapping_add(0x34));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54C85E; continue; }
                pc = 0x54C848;
                continue;
            }
            0x54C848 => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                if fl_a == 0 { pc = 0x54C840; continue; }
                pc = 0x54C859;
                continue;
            }
            0x54C859 => {
                pc = 0x54C4E5;
                continue;
            }
            0x54C85E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x54C4E5; continue; }
                pc = 0x54C866;
                continue;
            }
            0x54C866 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x448;
                esp = esp.wrapping_add(0x448);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54c880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54c880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54C880, 0);
        let mut pc = 0x54C880u32;
        loop {
            match pc {
            0x54C880 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                ecx = ecx.wrapping_add(0xFFFFFF9B);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x26;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x54C914; continue; }
                pc = 0x54C896;
                continue;
            }
            0x54C896 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x54C920)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x54C918));
                continue;
            }
            0x54C8A4 => {
                ecx = self.m.r32(eax.wrapping_add(0x84));
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C8B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5496d0(&mut r) { self.gen_bt.push(0x54C8B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C880, 0x54C8B7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54C8DD; continue; }
                pc = 0x54C8BB;
                continue;
            }
            0x54C8BB => {
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x64));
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
            0x54C8DD => {
                edx = self.m.r32(esi.wrapping_add(0x298C));
                eax = self.m.r32(esi.wrapping_add(0x2988));
                ecx = self.m.r32(esi.wrapping_add(0x28EC));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x24E8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C900);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549870(&mut r) { self.gen_bt.push(0x54C900); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C880, 0x54C900);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x54C8BB; continue; }
                pc = 0x54C904;
                continue;
            }
            0x54C904 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x24E8);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C914);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x54C914); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C880, 0x54C914);
                pc = 0x54C914;
                continue;
            }
            0x54C914 => {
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

    /// WA 0x54c950 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54c950(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54C950, 0);
        let mut pc = 0x54C950u32;
        loop {
            match pc {
            0x54C950 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x2C));
                esi = edi;
                esi = esi.wrapping_mul(0x1D0);
                let addo = self.m.r32(eax.wrapping_add(0x510));
                esi = esi.wrapping_add(self.m.r32(eax.wrapping_add(0x510)));
                fl_a = esi; fl_b = addo;
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x38);
                edx = esp.wrapping_add(0x3C);
                self.m.w32(ebx.wrapping_add(0x18), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C9A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x54C9A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C950, 0x54C9A2);
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54C9CF; continue; }
                pc = 0x54C9A9;
                continue;
            }
            0x54C9A9 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x50000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54C9BA;
                continue;
            }
            0x54C9BA => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54C9C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54c3b0(&mut r) { self.gen_bt.push(0x54C9C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54C950, 0x54C9C2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54CA0D; continue; }
                pc = 0x54C9C6;
                continue;
            }
            0x54C9C6 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54C9CF => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x48)) as u32) & 2) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x54C9E8; continue; }
                pc = 0x54C9D5;
                continue;
            }
            0x54C9D5 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6666; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x30000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54C9BA;
                continue;
            }
            0x54C9E8 => {
                esi = self.m.r32(esi.wrapping_add(0x8C));
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54C9BA;
                continue;
            }
            0x54CA0D => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54ca20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54ca20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54CA20, 0);
        let mut pc = 0x54CA20u32;
        loop {
            match pc {
            0x54CA20 => {
                ecx = self.m.r32(esi.wrapping_add(0x3470));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CA41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CA41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CA20, 0x54CA41);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x2950));
                if fl_a == fl_b { pc = 0x54CA57; continue; }
                pc = 0x54CA4D;
                continue;
            }
            0x54CA4D => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6C));
                pc = 0x54CA57;
                continue;
            }
            0x54CA57 => {
                eax = self.m.r32(esi.wrapping_add(0x2948));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x2948), (eax));
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                ecx = 0x64;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0xD0));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0xD0)));
                ecx = ecx.wrapping_mul(eax);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x298C)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x298C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x298C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x298C));
                fl_c = ((eax as u64) >> (32 - 7)) as u32 & 1;
                eax = eax.wrapping_shl(7 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (7 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (7 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54CABE; continue; }
                pc = 0x54CABA;
                continue;
            }
            0x54CABA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54CACA;
                continue;
            }
            0x54CABE => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54CACA; continue; }
                pc = 0x54CAC5;
                continue;
            }
            0x54CAC5 => {
                eax = 0x10000;
                pc = 0x54CACA;
                continue;
            }
            0x54CACA => {
                self.m.w32(esi.wrapping_add(0x298C), (eax));
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x6D));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54cb00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54cb00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54CB00, 0);
        let mut pc = 0x54CB00u32;
        loop {
            match pc {
            0x54CB00 => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CB21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CB21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CB00, 0x54CB21);
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54CBB6; continue; }
                pc = 0x54CB36;
                continue;
            }
            0x54CB36 => {
                edx = (self.m.r8(eax.wrapping_add(0x54CBC8)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54CBC0));
                continue;
            }
            0x54CB44 => {
                eax = self.m.r32(esi.wrapping_add(0x2990));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x54CB6D; continue; }
                pc = 0x54CB50;
                continue;
            }
            0x54CB50 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x2990), (edx));
                let addo = 0x66;
                ecx = ecx.wrapping_add(0x66);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xE0), (ecx));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54CB6D => {
                eax = self.m.r32(esi.wrapping_add(0x298C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x54CB92; continue; }
                pc = 0x54CB7B;
                continue;
            }
            0x54CB7B => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                let addo = 0x70;
                edx = edx.wrapping_add(0x70);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xE0), (edx));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54CB92 => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6A));
                self.m.w32(esi.wrapping_add(0x293C), (edx));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x6E));
                pc = 0x54CBB6;
                continue;
            }
            0x54CBB6 => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54cbf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54cbf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54CBF0, 0);
        let mut pc = 0x54CBF0u32;
        loop {
            match pc {
            0x54CBF0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                ecx = ecx.wrapping_add(0xFFFFFF9B);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x26;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x54CC91; continue; }
                pc = 0x54CC0A;
                continue;
            }
            0x54CC0A => {
                ecx = (self.m.r8(ecx.wrapping_add(0x54CCA0)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x54CC98));
                continue;
            }
            0x54CC18 => {
                fl_a = self.m.r32(esi.wrapping_add(0x29B8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54CC43; continue; }
                pc = 0x54CC21;
                continue;
            }
            0x54CC21 => {
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x64));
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
            0x54CC43 => {
                ecx = self.m.r32(eax.wrapping_add(0x84));
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CC56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5496d0(&mut r) { self.gen_bt.push(0x54CC56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CBF0, 0x54CC56);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54CC21; continue; }
                pc = 0x54CC5A;
                continue;
            }
            0x54CC5A => {
                edx = self.m.r32(esi.wrapping_add(0x2988));
                eax = self.m.r32(esi.wrapping_add(0x2984));
                ecx = self.m.r32(esi.wrapping_add(0x28EC));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x24E8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CC7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549870(&mut r) { self.gen_bt.push(0x54CC7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CBF0, 0x54CC7D);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x54CC21; continue; }
                pc = 0x54CC81;
                continue;
            }
            0x54CC81 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x24E8);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CC91);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x54CC91); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CBF0, 0x54CC91);
                pc = 0x54CC91;
                continue;
            }
            0x54CC91 => {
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

    /// WA 0x54ccd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54ccd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54CCD0, 0);
        let mut pc = 0x54CCD0u32;
        loop {
            match pc {
            0x54CCD0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(eax);
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(edx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (eax));
                ecx = self.m.r32(edx.wrapping_add(0x5C4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CD07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CD07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CCD0, 0x54CD07);
                edi = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CD16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x54CD16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CCD0, 0x54CD16);
                fl_a = eax; fl_b = 0x8000;
                self.m.w32(ebx, (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54CD31; continue; }
                pc = 0x54CD1F;
                continue;
            }
            0x54CD1F => {
                edx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x10000);
                self.m.w32(ebp, (0xFFFFFFFF));
                self.m.w32(ebx, (edx));
                pc = 0x54CD43;
                continue;
            }
            0x54CD31 => {
                ecx = 0x8000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebp, (1));
                self.m.w32(ebx, (ecx));
                pc = 0x54CD43;
                continue;
            }
            0x54CD43 => {
                eax = self.m.r32(ebx);
                fl_c = ((eax as u64) >> (32 - 7)) as u32 & 1;
                eax = eax.wrapping_shl(7 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0x7F;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (7 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (7 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54CD5D; continue; }
                pc = 0x54CD59;
                continue;
            }
            0x54CD59 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54CD69;
                continue;
            }
            0x54CD5D => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54CD69; continue; }
                pc = 0x54CD64;
                continue;
            }
            0x54CD64 => {
                eax = 0x10000;
                pc = 0x54CD69;
                continue;
            }
            0x54CD69 => {
                fl_a = self.m.r32(ebp); fl_b = 0;
                self.m.w32(ebx, (eax));
                ecx = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54CD7A; continue; }
                pc = 0x54CD73;
                continue;
            }
            0x54CD73 => {
                ecx = 0x20000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                pc = 0x54CD7A;
                continue;
            }
            0x54CD7A => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ecx = eax;
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = ecx;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = ecx;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x20));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx, (eax));
                edx = ecx;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                esi = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ecx, (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54ce00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54ce00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54CE00, 0);
        let mut pc = 0x54CE00u32;
        loop {
            match pc {
            0x54CE00 => {
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                ecx = self.m.r32(esp.wrapping_add(0x4C));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x44));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x44)));
                edx = self.m.r32(esp.wrapping_add(0x50));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x48));
                edx = edx.wrapping_sub(self.m.r32(esp.wrapping_add(0x48)));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x40));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x4C));
                ebp = self.m.r32(ebx.wrapping_add(0x347C));
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(eax.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(eax.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                eax = esp.wrapping_add(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = esp.wrapping_add(0x38);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CE59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54ccd0(&mut r) { self.gen_bt.push(0x54CE59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CE59);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ecx = esp.wrapping_add(0x38);
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                edx = self.m.r32(eax.wrapping_add(0x5C4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CE79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CE79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CE79);
                edi = self.m.r32(edi.wrapping_add(0x68));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                fl_a = eax; fl_b = edi;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54CEA2; continue; }
                pc = 0x54CE97;
                continue;
            }
            0x54CE97 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54CEA2 => {
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax.wrapping_add(0x20));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                fl_a = edx; fl_b = 3;
                edx = edx.wrapping_sub(3);
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x28));
                fl_a = ecx; fl_b = 3;
                ecx = ecx.wrapping_sub(3);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 3;
                edx = edx.wrapping_add(3);
                fl_a = edx; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) < 0 { pc = 0x54CE97; continue; }
                pc = 0x54CED3;
                continue;
            }
            0x54CED3 => {
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x54CEE8;
                continue;
            }
            0x54CEE0 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ebx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x54CEE8;
                continue;
            }
            0x54CEE8 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = self.m.r32(esp.wrapping_add(0x50));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x50)));
                fl_a = edi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                let addo = self.m.r32(esp.wrapping_add(0x54));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x54)));
                fl_a = ebx; fl_b = addo;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                eax = edi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if fl_a >= fl_b { pc = 0x54CE97; continue; }
                pc = 0x54CF22;
                continue;
            }
            0x54CF22 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = ebx;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x54CE97; continue; }
                pc = 0x54CF38;
                continue;
            }
            0x54CF38 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CF4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CF4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CF4A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CF52;
                continue;
            }
            0x54CF52 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CF61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CF61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CF61);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CF69;
                continue;
            }
            0x54CF69 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CF7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CF7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CF7B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CF83;
                continue;
            }
            0x54CF83 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CF92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CF92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CF92);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CF96;
                continue;
            }
            0x54CF96 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CFA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CFA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CFA2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CFA6;
                continue;
            }
            0x54CFA6 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CFB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CFB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CFB5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CFB9;
                continue;
            }
            0x54CFB9 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_add(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CFCB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CFCB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CFCB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CFCF;
                continue;
            }
            0x54CFCF => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_add(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CFDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CFDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CFDE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CFE2;
                continue;
            }
            0x54CFE2 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ecx);
                eax = ebx.wrapping_add(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54CFF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54CFF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54CFF4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D00F; continue; }
                pc = 0x54CFF8;
                continue;
            }
            0x54CFF8 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54CEE0; continue; }
                pc = 0x54D00F;
                continue;
            }
            0x54D00F => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54CE97; continue; }
                pc = 0x54D01B;
                continue;
            }
            0x54D01B => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x4C));
                ebp = self.m.r32(esp.wrapping_add(0x60));
                self.m.w32(esi.wrapping_add(0x24), (edx));
                edx = self.m.r32(esp.wrapping_add(0x50));
                self.m.w32(esi.wrapping_add(0x28), (edx));
                edx = self.m.r32(esp.wrapping_add(0x54));
                self.m.w32(esi.wrapping_add(0x2C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x58));
                self.m.w32(esi.wrapping_add(0x30), (edx));
                edx = self.m.r32(esp.wrapping_add(0x5C));
                self.m.w32(esi.wrapping_add(0x34), (edx));
                edx = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esi.wrapping_add(8), (ecx));
                ecx = esi.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x44), (edx));
                edx = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(esi.wrapping_add(4), (eax));
                eax = esi.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x40), (edx));
                edx = self.m.r32(esp.wrapping_add(0x6C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0));
                eax = self.m.r32(esp.wrapping_add(0x60));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx, (0));
                self.m.w32(esi.wrapping_add(0x18), (2));
                self.m.w32(esi.wrapping_add(0x38), (edi));
                self.m.w32(esi.wrapping_add(0x3C), (ebx));
                self.m.w32(esi.wrapping_add(0x48), (0xFFFFFFFF));
                self.m.w32(esi.wrapping_add(0x1C), (ebp));
                self.m.w32(esi.wrapping_add(0x20), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D0A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a130(&mut r) { self.gen_bt.push(0x54D0A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54CE00, 0x54D0A2);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54d0b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54d0b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54D0B0, 0);
        let mut pc = 0x54D0B0u32;
        loop {
            match pc {
            0x54D0B0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x18)));
                ebx = self.m.r32(ecx.wrapping_add(0x77C0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x14)));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54D0DD)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54D0E7; continue; }
                pc = 0x54D0E3;
                continue;
            }
            0x54D0E3 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54D0F3;
                continue;
            }
            0x54D0E7 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54D0F3; continue; }
                pc = 0x54D0EE;
                continue;
            }
            0x54D0EE => {
                eax = 0x10000;
                pc = 0x54D0F3;
                continue;
            }
            0x54D0F3 => {
                ecx = eax;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(8));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54D101)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54D10F; continue; }
                pc = 0x54D10B;
                continue;
            }
            0x54D10B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54D11B;
                continue;
            }
            0x54D10F => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54D11B; continue; }
                pc = 0x54D116;
                continue;
            }
            0x54D116 => {
                eax = 0x10000;
                pc = 0x54D11B;
                continue;
            }
            0x54D11B => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x14));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                edx = eax;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                esi = ecx.wrapping_add(edx.wrapping_mul(4));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi.wrapping_add(ecx.wrapping_mul(4));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x54d150 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54d150(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54D150, 0);
        let mut pc = 0x54D150u32;
        loop {
            match pc {
            0x54D150 => {
                fl_a = esp; fl_b = 0x420;
                esp = esp.wrapping_sub(0x420);
                ecx = self.m.r32(esp.wrapping_add(0x428));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x428));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x18), (eax));
                fl_a = self.m.r32(ebx.wrapping_add(0x24E4)); fl_b = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x54D188; continue; }
                pc = 0x54D179;
                continue;
            }
            0x54D179 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x420;
                esp = esp.wrapping_add(0x420);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54D188 => {
                edx = self.m.r32(esp.wrapping_add(0x43C));
                ebp = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0xC8));
                edi = edx;
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(ebp.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                esi = ebp.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D1B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x54D1B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D150, 0x54D1B1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D179; continue; }
                pc = 0x54D1B5;
                continue;
            }
            0x54D1B5 => {
                eax = self.m.r32(edi.wrapping_add(0x5C));
                edi = self.m.r32(edi.wrapping_add(0x48));
                esi = self.m.r32(ebp.wrapping_add(0x528));
                edi = edi.wrapping_mul(eax);
                edx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(8);
                eax = esp.wrapping_add(0x18);
                ecx = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x30), (edx));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D1DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed20(&mut r) { self.gen_bt.push(0x54D1DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D150, 0x54D1DD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D179; continue; }
                pc = 0x54D1E1;
                continue;
            }
            0x54D1E1 => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x54D1E5;
                continue;
            }
            0x54D1E5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x54D35B; continue; }
                pc = 0x54D1EF;
                continue;
            }
            0x54D1EF => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x98);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D20A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54D20A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D150, 0x54D20A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D35B; continue; }
                pc = 0x54D212;
                continue;
            }
            0x54D212 => {
                eax = self.m.r32(esp.wrapping_add(0x98));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xC8));
                if fl_a == fl_b { pc = 0x54D35B; continue; }
                pc = 0x54D225;
                continue;
            }
            0x54D225 => {
                ecx = self.m.r32(esi.wrapping_add(0x84));
                esi = self.m.r32(esi.wrapping_add(0x88));
                let addo = 0x40000;
                esi = esi.wrapping_add(0x40000);
                fl_a = esi; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                self.m.w32(esp.wrapping_add(0x20), (esi));
                self.m.w32(esp.wrapping_add(0x14), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D24D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564730(&mut r) { self.gen_bt.push(0x54D24D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D150, 0x54D24D);
                fl_a = self.m.r32(ebx.wrapping_add(0x24E4)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54D35B; continue; }
                pc = 0x54D25A;
                continue;
            }
            0x54D25A => {
                ebp = ebx.wrapping_add(0x20E4);
                pc = 0x54D260;
                continue;
            }
            0x54D260 => {
                ecx = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                edi = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(esi.wrapping_add(0x84));
                eax = self.m.r32(esi.wrapping_add(0x88));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D28E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54D28E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D150, 0x54D28E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D341; continue; }
                pc = 0x54D296;
                continue;
            }
            0x54D296 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x30));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x44C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x58);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D2CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54ce00(&mut r) { self.gen_bt.push(0x54D2CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D150, 0x54D2CC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D30C; continue; }
                pc = 0x54D2D0;
                continue;
            }
            0x54D2D0 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54D2EC; continue; }
                pc = 0x54D2D7;
                continue;
            }
            0x54D2D7 => {
                eax = self.m.r32(esp.wrapping_add(0x438));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D2E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a8f0(&mut r) { self.gen_bt.push(0x54D2E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D150, 0x54D2E8);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54D307; continue; }
                pc = 0x54D2EC;
                continue;
            }
            0x54D2EC => {
                eax = self.m.r32(esp.wrapping_add(0x438));
                ecx = 0x18;
                esi = esp.wrapping_add(0x38);
                edi = eax;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(0x48), (ecx));
                pc = 0x54D307;
                continue;
            }
            0x54D307 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x54D30C;
                continue;
            }
            0x54D30C => {
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                edx = self.m.r32(eax.wrapping_add(0x34));
                edi = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0x34), (2));
                eax = self.m.r32(esp.wrapping_add(0x20));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D334);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54D334); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D150, 0x54D334);
                ecx = self.m.r32(ebx.wrapping_add(0x3474));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x34), (edx));
                pc = 0x54D341;
                continue;
            }
            0x54D341 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 8;
                ebp = ebp.wrapping_add(8);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x24E4));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54D260; continue; }
                pc = 0x54D35B;
                continue;
            }
            0x54D35B => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54D370;
                continue;
            }
            0x54D370 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54D38E; continue; }
                pc = 0x54D378;
                continue;
            }
            0x54D378 => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if fl_a == 0 { pc = 0x54D370; continue; }
                pc = 0x54D389;
                continue;
            }
            0x54D389 => {
                pc = 0x54D1E5;
                continue;
            }
            0x54D38E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x54D1E5; continue; }
                pc = 0x54D396;
                continue;
            }
            0x54D396 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x420;
                esp = esp.wrapping_add(0x420);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54d3b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54d3b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54D3B0, 0);
        let mut pc = 0x54D3B0u32;
        loop {
            match pc {
            0x54D3B0 => {
                ecx = self.m.r32(esi.wrapping_add(0x3470));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D3D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54D3D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D3B0, 0x54D3D1);
                self.m.w32(esi.wrapping_add(0xE0), (0x6D));
                self.m.w32(esi.wrapping_add(0x292C), (5));
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x70));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54d410 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54d410(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54D410, 0);
        let mut pc = 0x54D410u32;
        loop {
            match pc {
            0x54D410 => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D431);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54D431); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D410, 0x54D431);
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54D49D; continue; }
                pc = 0x54D442;
                continue;
            }
            0x54D442 => {
                edx = (self.m.r8(eax.wrapping_add(0x54D4AC)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54D4A4));
                continue;
            }
            0x54D450 => {
                eax = self.m.r32(esi.wrapping_add(0x2980));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x54D479; continue; }
                pc = 0x54D45C;
                continue;
            }
            0x54D45C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x2980), (ecx));
                let addo = 0x66;
                edx = edx.wrapping_add(0x66);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xE0), (edx));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54D479 => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6A));
                self.m.w32(esi.wrapping_add(0x293C), (ecx));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x71));
                pc = 0x54D49D;
                continue;
            }
            0x54D49D => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54d4e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54d4e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54D4E0, 0);
        let mut pc = 0x54D4E0u32;
        loop {
            match pc {
            0x54D4E0 => {
                ecx = self.m.r32(eax.wrapping_add(0x3474));
                ecx = self.m.r32(ecx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                ecx = ecx.wrapping_add(0xFFFFFF9B);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54D513; continue; }
                pc = 0x54D4F1;
                continue;
            }
            0x54D4F1 => {
                edx = (self.m.r8(ecx.wrapping_add(0x54D51C)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54D514));
                continue;
            }
            0x54D4FF => {
                ecx = self.m.r32(eax.wrapping_add(0x2988));
                ecx = eax.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x24E8);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D513);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x54D513); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D4E0, 0x54D513);
                pc = 0x54D513;
                continue;
            }
            0x54D513 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54d550 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54d550(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54D550, 0);
        let mut pc = 0x54D550u32;
        loop {
            match pc {
            0x54D550 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                eax = edi;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_a = eax; fl_b = 0x80000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54D56C; continue; }
                pc = 0x54D565;
                continue;
            }
            0x54D565 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54D56C => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = ebp;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x20));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 0x140000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54D565; continue; }
                pc = 0x54D592;
                continue;
            }
            0x54D592 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(edx.wrapping_add(0x2C));
                ebp = eax;
                ebp = ebp.wrapping_mul(0x1D0);
                let addo = self.m.r32(edx.wrapping_add(0x510));
                ebp = ebp.wrapping_add(self.m.r32(edx.wrapping_add(0x510)));
                fl_a = ebp; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = esi;
                self.m.w32(ecx.wrapping_add(8), (ebp));
                edx = (edx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                ebp = ecx.wrapping_add(0x10);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(4), (eax));
                eax = ecx.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(ecx.wrapping_add(0x34), (edx));
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x38), (edx));
                self.m.w32(ecx.wrapping_add(0x3C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0));
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp, (0));
                self.m.w32(ecx.wrapping_add(0x18), (1));
                self.m.w32(ecx.wrapping_add(0x24), (esi));
                self.m.w32(ecx.wrapping_add(0x28), (edi));
                self.m.w32(ecx.wrapping_add(0x2C), (esi));
                self.m.w32(ecx.wrapping_add(0x30), (edi));
                self.m.w32(ecx.wrapping_add(0x1C), (edx));
                self.m.w32(ecx.wrapping_add(0x20), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D60C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a130(&mut r) { self.gen_bt.push(0x54D60C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D550, 0x54D60C);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54d620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54d620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54D620, 0);
        let mut pc = 0x54D620u32;
        loop {
            match pc {
            0x54D620 => {
                fl_a = esp; fl_b = 0x418;
                esp = esp.wrapping_sub(0x418);
                ecx = self.m.r32(esp.wrapping_add(0x420));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x424));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x18), (eax));
                fl_a = self.m.r32(ebp.wrapping_add(0x24E4)); fl_b = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x54D658; continue; }
                pc = 0x54D649;
                continue;
            }
            0x54D649 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54D658 => {
                edx = self.m.r32(esp.wrapping_add(0x434));
                ebx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ebp.wrapping_add(0xC8));
                edi = edx;
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(ebx.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(ebx.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                esi = ebx.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D681);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x54D681); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D620, 0x54D681);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D649; continue; }
                pc = 0x54D685;
                continue;
            }
            0x54D685 => {
                eax = self.m.r32(edi.wrapping_add(0x38));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x54D6A5; continue; }
                pc = 0x54D68D;
                continue;
            }
            0x54D68D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x54D649; continue; }
                pc = 0x54D692;
                continue;
            }
            0x54D692 => {
                edx = esp.wrapping_add(0x1C);
                ecx = edi.wrapping_add(0x3C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x24);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D6A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a740(&mut r) { self.gen_bt.push(0x54D6A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D620, 0x54D6A3);
                pc = 0x54D6B4;
                continue;
            }
            0x54D6A5 => {
                edi = self.m.r32(edi.wrapping_add(0x54));
                eax = edi.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                pc = 0x54D6B4;
                continue;
            }
            0x54D6B4 => {
                esi = self.m.r32(ebx.wrapping_add(0x528));
                eax = esp.wrapping_add(0x24);
                ecx = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D6C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed20(&mut r) { self.gen_bt.push(0x54D6C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D620, 0x54D6C7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D649; continue; }
                pc = 0x54D6CF;
                continue;
            }
            0x54D6CF => {
                esi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x54D6D3;
                continue;
            }
            0x54D6D3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x54D81A; continue; }
                pc = 0x54D6DD;
                continue;
            }
            0x54D6DD => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x90);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D6F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54D6F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D620, 0x54D6F8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D81A; continue; }
                pc = 0x54D700;
                continue;
            }
            0x54D700 => {
                eax = self.m.r32(esp.wrapping_add(0x90));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xC8));
                if fl_a == fl_b { pc = 0x54D81A; continue; }
                pc = 0x54D713;
                continue;
            }
            0x54D713 => {
                ecx = self.m.r32(esi.wrapping_add(0x84));
                edx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x24E4));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebx = edx;
                fl_c = (ebx >> (31 - 1)) & 1;
                ebx = (ebx >> (0x1F & 31));
                fl_a = ebx; fl_b = 0;
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54D748; continue; }
                pc = 0x54D743;
                continue;
            }
            0x54D743 => {
                ebx = 1;
                pc = 0x54D748;
                continue;
            }
            0x54D748 => {
                eax = self.m.r32(ebp.wrapping_add(0x2948));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x2948), (eax));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ebx as u64; if d == 0 { return Err(Gap::Insn(0x54D764)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54D81A; continue; }
                pc = 0x54D772;
                continue;
            }
            0x54D772 => {
                eax = ebp.wrapping_add(edx.wrapping_mul(8)).wrapping_add(0x20E4);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x54D784;
                continue;
            }
            0x54D780 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x54D784;
                continue;
            }
            0x54D784 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                edi = (((self.m.r16(eax.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                esi = (((self.m.r16(eax) as u32) as u16 as i16 as i32) as u32);
                eax = self.m.r32(esp.wrapping_add(0x434));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 16)) as u32 & 1;
                esi = esi.wrapping_shl(0x10 & 31);
                fl_a = esi; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x48);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D7B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d550(&mut r) { self.gen_bt.push(0x54D7B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D620, 0x54D7B7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D7F9; continue; }
                pc = 0x54D7BB;
                continue;
            }
            0x54D7BB => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54D7D9; continue; }
                pc = 0x54D7C2;
                continue;
            }
            0x54D7C2 => {
                ecx = self.m.r32(esp.wrapping_add(0x430));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D7D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a8f0(&mut r) { self.gen_bt.push(0x54D7D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D620, 0x54D7D5);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54D7F4; continue; }
                pc = 0x54D7D9;
                continue;
            }
            0x54D7D9 => {
                eax = self.m.r32(esp.wrapping_add(0x430));
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = 0x18;
                esi = esp.wrapping_add(0x30);
                edi = eax;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                self.m.w32(eax.wrapping_add(0x38), (edx));
                pc = 0x54D7F4;
                continue;
            }
            0x54D7F4 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x54D7F9;
                continue;
            }
            0x54D7F9 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                eax = ebx.wrapping_mul(8);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x24E4));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54D780; continue; }
                pc = 0x54D81A;
                continue;
            }
            0x54D81A => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54D830;
                continue;
            }
            0x54D830 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54D84E; continue; }
                pc = 0x54D838;
                continue;
            }
            0x54D838 => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                if fl_a == 0 { pc = 0x54D830; continue; }
                pc = 0x54D849;
                continue;
            }
            0x54D849 => {
                pc = 0x54D6D3;
                continue;
            }
            0x54D84E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x54D6D3; continue; }
                pc = 0x54D856;
                continue;
            }
            0x54D856 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54d870 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54d870(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54D870, 0);
        let mut pc = 0x54D870u32;
        loop {
            match pc {
            0x54D870 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D887);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54d620(&mut r) { self.gen_bt.push(0x54D887); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54D887);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D8CF; continue; }
                pc = 0x54D88B;
                continue;
            }
            0x54D88B => {
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x84));
                edx = self.m.r32(eax.wrapping_add(0x88));
                eax = self.m.r32(ebp.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ecx = ebx.wrapping_add(eax.wrapping_mul(8));
                eax = (((self.m.r16(ecx.wrapping_add(0x20E4)) as u32) as u16 as i16 as i32) as u32);
                ecx = (((self.m.r16(ecx.wrapping_add(0x20E6)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D8C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5496d0(&mut r) { self.gen_bt.push(0x54D8C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54D8C8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D8DB; continue; }
                pc = 0x54D8CC;
                continue;
            }
            0x54D8CC => {
                self.m.w32(ebp.wrapping_add(0x18), (eax));
                pc = 0x54D8CF;
                continue;
            }
            0x54D8CF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x54D8DB => {
                ecx = self.m.r32(ebp.wrapping_add(0x38));
                edx = (((self.m.r16(ebx.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x20E4)) as u32) as u16 as i16 as i32) as u32);
                edi = (((self.m.r16(ebx.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x20E6)) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                eax = ebx.wrapping_add(ecx.wrapping_mul(8));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D903);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54D903); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54D903);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54D943; continue; }
                pc = 0x54D907;
                continue;
            }
            0x54D907 => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                ebp = self.m.r32(eax.wrapping_add(0x34));
                self.m.w32(eax.wrapping_add(0x34), (2));
                eax = self.m.r32(esp.wrapping_add(0x24));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D92E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54D92E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54D92E);
                ecx = self.m.r32(ebx.wrapping_add(0x3474));
                self.m.w32(ecx.wrapping_add(0x34), (ebp));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x54D943 => {
                edx = self.m.r32(ebp.wrapping_add(0x30));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x28EC));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx.wrapping_add(0x24E8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D960);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549870(&mut r) { self.gen_bt.push(0x54D960); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54D960);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) >= 0 { pc = 0x54D9A8; continue; }
                pc = 0x54D968;
                continue;
            }
            0x54D968 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_add(0x18), (0));
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                ebp = self.m.r32(eax.wrapping_add(0x34));
                self.m.w32(eax.wrapping_add(0x34), (2));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D993);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54D993); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54D993);
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                self.m.w32(eax.wrapping_add(0x34), (ebp));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x54D9A8 => {
                ecx = (((self.m.r16(ebx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x24E8)) as u32) as u16 as i16 as i32) as u32);
                edi = (((self.m.r16(ebx.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x24EA)) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D9CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54D9CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54D9CA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54D968; continue; }
                pc = 0x54D9CE;
                continue;
            }
            0x54D9CE => {
                eax = self.m.r32(ebp.wrapping_add(0x20));
                ecx = ebp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x1C));
                edx = ebp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54D9EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a130(&mut r) { self.gen_bt.push(0x54D9EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54D9EE);
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x34));
                edx = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(0x34), (2));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DA16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54DA16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54D870, 0x54DA16);
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x34), (ecx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(0x3C), (edx));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x54da40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54da40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54DA40, 0);
        let mut pc = 0x54DA40u32;
        loop {
            match pc {
            0x54DA40 => {
                ecx = self.m.r32(eax.wrapping_add(0x2948));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x2948), (ecx));
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                edx = 0x64;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0xD0));
                edx = edx.wrapping_sub(self.m.r32(eax.wrapping_add(0xD0)));
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                edx = edx.wrapping_mul(ecx);
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0x2988)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0x2988), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2988)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x2988));
                edx = self.m.r32(eax.wrapping_add(0x2990));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x2930), (ecx));
                ecx = (((self.m.r16(eax.wrapping_add(0x298E)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(eax.wrapping_add(0x2934), (ecx));
                self.m.w32(eax.wrapping_add(0x2938), (edx));
                self.m.w32(eax.wrapping_add(0xE0), (0x6E));
                self.m.w32(eax.wrapping_add(0x293C), (0));
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                self.m.w32(eax.wrapping_add(0xD4), (0x73));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54dad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54dad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54DAD0, 0);
        let mut pc = 0x54DAD0u32;
        loop {
            match pc {
            0x54DAD0 => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DAF1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DAF1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DAD0, 0x54DAF1);
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54DB38; continue; }
                pc = 0x54DB02;
                continue;
            }
            0x54DB02 => {
                edx = (self.m.r8(eax.wrapping_add(0x54DB48)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54DB40));
                continue;
            }
            0x54DB10 => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6A));
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x74));
                pc = 0x54DB38;
                continue;
            }
            0x54DB38 => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54db70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54db70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54DB70, 0);
        let mut pc = 0x54DB70u32;
        loop {
            match pc {
            0x54DB70 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                ecx = ecx.wrapping_add(0xFFFFFF9B);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x26;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x54DC04; continue; }
                pc = 0x54DB86;
                continue;
            }
            0x54DB86 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x54DC10)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x54DC08));
                continue;
            }
            0x54DB94 => {
                ecx = self.m.r32(eax.wrapping_add(0x84));
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DBA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5496d0(&mut r) { self.gen_bt.push(0x54DBA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DB70, 0x54DBA7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DBCD; continue; }
                pc = 0x54DBAB;
                continue;
            }
            0x54DBAB => {
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x64));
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
            0x54DBCD => {
                edx = self.m.r32(esi.wrapping_add(0x2984));
                eax = self.m.r32(esi.wrapping_add(0x2980));
                ecx = self.m.r32(esi.wrapping_add(0x28EC));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x24E8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DBF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549870(&mut r) { self.gen_bt.push(0x54DBF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DB70, 0x54DBF0);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x54DBAB; continue; }
                pc = 0x54DBF4;
                continue;
            }
            0x54DBF4 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x24E8);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DC04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x54DC04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DB70, 0x54DC04);
                pc = 0x54DC04;
                continue;
            }
            0x54DC04 => {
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

    /// WA 0x54dc40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54dc40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54DC40, 0);
        let mut pc = 0x54DC40u32;
        loop {
            match pc {
            0x54DC40 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x347C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x34));
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(ecx.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(ecx.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x90)); fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a != fl_b { pc = 0x54DCEB; continue; }
                pc = 0x54DC79;
                continue;
            }
            0x54DC79 => {
                fl_a = ebx; fl_b = 0xFF300000;
                edx = self.m.r32(ecx.wrapping_add(0x528));
                eax = self.m.r32(edx.wrapping_add(0x22C));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x10), (0xFF300000));
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54DCCB; continue; }
                pc = 0x54DC9D;
                continue;
            }
            0x54DC9D => {
                edx = self.m.r32(edi.wrapping_add(0x44));
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x54)));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                pc = 0x54DCB9;
                continue;
            }
            0x54DCB9 => {
                let addo = self.m.r32(esp.wrapping_add(0x18));
                ebp = ebp.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = ebp; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(ebp)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54DCB9; continue; }
                pc = 0x54DCCB;
                continue;
            }
            0x54DCCB => {
                eax = self.m.r32(edi.wrapping_add(0x40));
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0x3C)));
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x54)));
                ebp = self.m.r32(esp.wrapping_add(0x40));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x14));
                ebp = ebp.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                pc = 0x54DD05;
                continue;
            }
            0x54DCEB => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                ebp = self.m.r32(esp.wrapping_add(0x40));
                let addo = 0xD00000;
                eax = eax.wrapping_add(0xD00000);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x48)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                pc = 0x54DD05;
                continue;
            }
            0x54DD05 => {
                edx = self.m.r32(esp.wrapping_add(0x40));
                eax = ebx.wrapping_add(0xD00000);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                fl_a = edx; fl_b = ebp;
                edx = edx.wrapping_sub(ebp);
                eax = esp.wrapping_add(0x20);
                self.m.w32(esp.wrapping_add(0x20), (edx));
                ecx = self.m.r32(ecx.wrapping_add(0x5C4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DD26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DD26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DD26);
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ecx;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x30));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                fl_a = edi; fl_b = 0xD00000;
                edi = edi.wrapping_sub(0xD00000);
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54DEB8; continue; }
                pc = 0x54DD7B;
                continue;
            }
            0x54DD7B => {
                pc = 0x54DD80;
                continue;
            }
            0x54DD80 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = edi.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DD95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DD95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DD95);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DD9D;
                continue;
            }
            0x54DD9D => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = edi.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DDAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DDAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DDAF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DDB7;
                continue;
            }
            0x54DDB7 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = edi.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DDCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DDCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DDCC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DDD4;
                continue;
            }
            0x54DDD4 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DDE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DDE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DDE6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DDEE;
                continue;
            }
            0x54DDEE => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DDFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DDFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DDFD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DE05;
                continue;
            }
            0x54DE05 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DE17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DE17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DE17);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DE1F;
                continue;
            }
            0x54DE1F => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = edi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DE34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DE34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DE34);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DE3C;
                continue;
            }
            0x54DE3C => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = edi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DE4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DE4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DE4E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DE52;
                continue;
            }
            0x54DE52 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = edi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DE67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54DE67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DE67);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54DEC3; continue; }
                pc = 0x54DE6B;
                continue;
            }
            0x54DE6B => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 0x10000;
                ecx = ecx.wrapping_add(0x10000);
                fl_a = ecx; fl_b = addo;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x30));
                fl_a = edi; fl_b = 0xD00000;
                edi = edi.wrapping_sub(0xD00000);
                let addo = ebp;
                ebx = ebx.wrapping_add(ebp);
                fl_a = ebx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(0x2C));
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54DD80; continue; }
                pc = 0x54DEB8;
                continue;
            }
            0x54DEB8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54DEC3 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = self.m.r32(ecx.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x54DEEA; continue; }
                pc = 0x54DED0;
                continue;
            }
            0x54DED0 => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                ebp = self.m.r32(esp.wrapping_add(0x40));
                let addo = 0xD00000;
                eax = eax.wrapping_add(0xD00000);
                fl_a = eax; fl_b = addo;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x48)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                pc = 0x54DEEA;
                continue;
            }
            0x54DEEA => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(esi.wrapping_add(0x24), (edx));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(esi.wrapping_add(0x28), (edx));
                edx = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(esi.wrapping_add(0x2C), (edx));
                edx = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(esi.wrapping_add(8), (ecx));
                ecx = esi.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x30), (edx));
                self.m.w32(esi.wrapping_add(0x40), (edx));
                edx = self.m.r32(esp.wrapping_add(0x58));
                self.m.w32(esi.wrapping_add(4), (eax));
                eax = esi.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x44), (edx));
                edx = self.m.r32(esp.wrapping_add(0x58));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3C), (ebp));
                ebp = self.m.r32(esp.wrapping_add(0x58));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0));
                eax = self.m.r32(esp.wrapping_add(0x48));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx, (0));
                self.m.w32(esi.wrapping_add(0x18), (4));
                self.m.w32(esi.wrapping_add(0x34), (ebx));
                self.m.w32(esi.wrapping_add(0x38), (edi));
                self.m.w32(esi.wrapping_add(0x48), (0xFFFFFFFF));
                self.m.w32(esi.wrapping_add(0x1C), (ebp));
                self.m.w32(esi.wrapping_add(0x20), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DF69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a130(&mut r) { self.gen_bt.push(0x54DF69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DC40, 0x54DF69);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x2C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54df80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54df80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54DF80, 0);
        let mut pc = 0x54DF80u32;
        loop {
            match pc {
            0x54DF80 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx);
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                if (fl_a as i32) <= 0 { pc = 0x54DF91; continue; }
                pc = 0x54DF8F;
                continue;
            }
            0x54DF8F => {
                if fl_a != 0 { pc = 0x54DFCB; continue; }
                pc = 0x54DF91;
                continue;
            }
            0x54DF91 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x85;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54DFC0; continue; }
                pc = 0x54DFA3;
                continue;
            }
            0x54DFA3 => {
                { let v = 0x714; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54DFB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x54DFB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54DF80, 0x54DFB7);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x7EF4), (eax));
                pc = 0x54DFC0;
                continue;
            }
            0x54DFC0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0x7FFFFFFF;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54DFCB => {
                eax = self.m.r32(ecx.wrapping_add(0xC));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x14));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x14)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = self.m.r32(ecx.wrapping_add(8));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x10));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(0x10)));
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54DFE6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54DFF0; continue; }
                pc = 0x54DFEC;
                continue;
            }
            0x54DFEC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54DFFC;
                continue;
            }
            0x54DFF0 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54DFFC; continue; }
                pc = 0x54DFF7;
                continue;
            }
            0x54DFF7 => {
                eax = 0x10000;
                pc = 0x54DFFC;
                continue;
            }
            0x54DFFC => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x14));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x14)));
                ecx = eax.wrapping_add(eax.wrapping_mul(4));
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
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x54e030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E030, 0);
        let mut pc = 0x54E030u32;
        loop {
            match pc {
            0x54E030 => {
                fl_a = esp; fl_b = 0x42C;
                esp = esp.wrapping_sub(0x42C);
                ecx = self.m.r32(esp.wrapping_add(0x434));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x434));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x18), (eax));
                fl_a = self.m.r32(ebx.wrapping_add(0x24E4)); fl_b = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if fl_a != fl_b { pc = 0x54E068; continue; }
                pc = 0x54E059;
                continue;
            }
            0x54E059 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x42C;
                esp = esp.wrapping_add(0x42C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54E068 => {
                edx = self.m.r32(esp.wrapping_add(0x448));
                ebp = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0xC8));
                edi = edx;
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(ebp.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(ebp.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                esi = ebp.wrapping_add(0x4628);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E091);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x54E091); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E030, 0x54E091);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E059; continue; }
                pc = 0x54E095;
                continue;
            }
            0x54E095 => {
                eax = self.m.r32(edi.wrapping_add(0x68));
                edx = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x10);
                esi = eax;
                eax = self.m.r32(edi.wrapping_add(0x104));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x54E0AE; continue; }
                pc = 0x54E0A9;
                continue;
            }
            0x54E0A9 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x54E0BF; continue; }
                pc = 0x54E0AE;
                continue;
            }
            0x54E0AE => {
                eax = self.m.r32(edi.wrapping_add(0x12C));
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0x10C)));
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                pc = 0x54E0BF;
                continue;
            }
            0x54E0BF => {
                eax = self.m.r32(edi.wrapping_add(0x3C));
                ecx = eax;
                eax = eax.wrapping_mul(edx);
                ecx = ecx.wrapping_mul(esi);
                esi = self.m.r32(ebp.wrapping_add(0x528));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x230));
                ecx = ecx.wrapping_mul(self.m.r32(edi.wrapping_add(0x34)));
                self.m.w32(esp.wrapping_add(0x24), (eax));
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
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = esp.wrapping_add(0x20);
                ecx = esp.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E104);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed20(&mut r) { self.gen_bt.push(0x54E104); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E030, 0x54E104);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E059; continue; }
                pc = 0x54E10C;
                continue;
            }
            0x54E10C => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x54E110;
                continue;
            }
            0x54E110 => {
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x54E305; continue; }
                pc = 0x54E11A;
                continue;
            }
            0x54E11A => {
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0xA0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E135);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54E135); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E030, 0x54E135);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E305; continue; }
                pc = 0x54E13D;
                continue;
            }
            0x54E13D => {
                eax = self.m.r32(esp.wrapping_add(0xA0));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xC8));
                if fl_a == fl_b { pc = 0x54E305; continue; }
                pc = 0x54E150;
                continue;
            }
            0x54E150 => {
                ecx = self.m.r32(esi.wrapping_add(0x84));
                edx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x24E4));
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = edx;
                fl_c = (esi >> (31 - 1)) & 1;
                esi = (esi >> (0x1F & 31));
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 1;
                self.m.w32(esp.wrapping_add(0x18), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54E190; continue; }
                pc = 0x54E184;
                continue;
            }
            0x54E184 => {
                self.m.w32(esp.wrapping_add(0x18), (1));
                esi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x54E190;
                continue;
            }
            0x54E190 => {
                eax = self.m.r32(ebx.wrapping_add(0x2948));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x2948), (eax));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = esi as u64; if d == 0 { return Err(Gap::Insn(0x54E1AC)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                self.m.w32(esp.wrapping_add(0x20), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E1BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564730(&mut r) { self.gen_bt.push(0x54E1BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E030, 0x54E1BA);
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(0x24E4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54E305; continue; }
                pc = 0x54E1C6;
                continue;
            }
            0x54E1C6 => {
                ebp = ebx.wrapping_add(edi.wrapping_mul(8)).wrapping_add(0x20E4);
                pc = 0x54E1CD;
                continue;
            }
            0x54E1CD => {
                fl_a = self.m.r32(esp.wrapping_add(0x448)); fl_b = 0x36;
                if fl_a != fl_b { pc = 0x54E1F4; continue; }
                pc = 0x54E1D7;
                continue;
            }
            0x54E1D7 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54E2E6; continue; }
                pc = 0x54E1F4;
                continue;
            }
            0x54E1F4 => {
                ecx = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                edi = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(esi.wrapping_add(0x84));
                eax = self.m.r32(esi.wrapping_add(0x88));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E222);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54E222); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E030, 0x54E222);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E2E2; continue; }
                pc = 0x54E22A;
                continue;
            }
            0x54E22A => {
                edx = self.m.r32(esp.wrapping_add(0x44C));
                eax = self.m.r32(esp.wrapping_add(0x38));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x44));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x460));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x68);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E26D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54dc40(&mut r) { self.gen_bt.push(0x54E26D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E030, 0x54E26D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E2AD; continue; }
                pc = 0x54E271;
                continue;
            }
            0x54E271 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54E28D; continue; }
                pc = 0x54E278;
                continue;
            }
            0x54E278 => {
                edx = self.m.r32(esp.wrapping_add(0x444));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E289);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a8f0(&mut r) { self.gen_bt.push(0x54E289); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E030, 0x54E289);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54E2A8; continue; }
                pc = 0x54E28D;
                continue;
            }
            0x54E28D => {
                eax = self.m.r32(esp.wrapping_add(0x444));
                ecx = 0x18;
                esi = esp.wrapping_add(0x40);
                edi = eax;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(eax.wrapping_add(0x48), (ecx));
                pc = 0x54E2A8;
                continue;
            }
            0x54E2A8 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x54E2AD;
                continue;
            }
            0x54E2AD => {
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                edx = self.m.r32(eax.wrapping_add(0x34));
                edi = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x34), (2));
                eax = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x38), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E2D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54E2D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E030, 0x54E2D5);
                ecx = self.m.r32(ebx.wrapping_add(0x3474));
                edx = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(ecx.wrapping_add(0x34), (edx));
                pc = 0x54E2E2;
                continue;
            }
            0x54E2E2 => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x54E2E6;
                continue;
            }
            0x54E2E6 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                eax = esi.wrapping_mul(8);
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x24E4));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54E1CD; continue; }
                pc = 0x54E305;
                continue;
            }
            0x54E305 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54E316;
                continue;
            }
            0x54E316 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54E334; continue; }
                pc = 0x54E31E;
                continue;
            }
            0x54E31E => {
                esi = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if fl_a == 0 { pc = 0x54E316; continue; }
                pc = 0x54E32F;
                continue;
            }
            0x54E32F => {
                pc = 0x54E110;
                continue;
            }
            0x54E334 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x54E110; continue; }
                pc = 0x54E33C;
                continue;
            }
            0x54E33C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = eax;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x42C;
                esp = esp.wrapping_add(0x42C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54e360 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e360(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E360, 0);
        let mut pc = 0x54E360u32;
        loop {
            match pc {
            0x54E360 => {
                fl_a = esp; fl_b = 0x64;
                esp = esp.wrapping_sub(0x64);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x6C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E378);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e030(&mut r) { self.gen_bt.push(0x54E378); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E360, 0x54E378);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E3B7; continue; }
                pc = 0x54E37C;
                continue;
            }
            0x54E37C => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E38A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e030(&mut r) { self.gen_bt.push(0x54E38A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E360, 0x54E38A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E3A9; continue; }
                pc = 0x54E38E;
                continue;
            }
            0x54E38E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E398);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a8f0(&mut r) { self.gen_bt.push(0x54E398); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E360, 0x54E398);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54E3A9; continue; }
                pc = 0x54E39C;
                continue;
            }
            0x54E39C => {
                ecx = 0x18;
                esi = esp.wrapping_add(0x10);
                edi = ebx;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                pc = 0x54E3A9;
                continue;
            }
            0x54E3A9 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x64;
                esp = esp.wrapping_add(0x64);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54E3B7 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x64;
                esp = esp.wrapping_add(0x64);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54e3d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e3d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E3D0, 0);
        let mut pc = 0x54E3D0u32;
        loop {
            match pc {
            0x54E3D0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x2934), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(0x2930), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x2950), (0x28));
                esi = self.m.r32(ecx.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0xD778)); fl_b = 0x103;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54E412; continue; }
                pc = 0x54E406;
                continue;
            }
            0x54E406 => {
                self.m.w32(eax.wrapping_add(0x2938), (1));
                pc = 0x54E420;
                continue;
            }
            0x54E412 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E29)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x54E420; continue; }
                pc = 0x54E41A;
                continue;
            }
            0x54E41A => {
                self.m.w32(eax.wrapping_add(0x2938), (edx));
                pc = 0x54E420;
                continue;
            }
            0x54E420 => {
                self.m.w32(eax.wrapping_add(0x293C), (edx));
                self.m.w32(eax.wrapping_add(0x2928), (0xA));
                self.m.w32(eax.wrapping_add(0xD4), (0x75));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54e440 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e440(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E440, 0);
        let mut pc = 0x54E440u32;
        loop {
            match pc {
            0x54E440 => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54E461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E440, 0x54E461);
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54E4A8; continue; }
                pc = 0x54E472;
                continue;
            }
            0x54E472 => {
                edx = (self.m.r8(eax.wrapping_add(0x54E4B8)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54E4B0));
                continue;
            }
            0x54E480 => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6A));
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x77));
                pc = 0x54E4A8;
                continue;
            }
            0x54E4A8 => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54e4e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e4e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E4E0, 0);
        let mut pc = 0x54E4E0u32;
        loop {
            match pc {
            0x54E4E0 => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E501);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54E501); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E4E0, 0x54E501);
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54E53E; continue; }
                pc = 0x54E512;
                continue;
            }
            0x54E512 => {
                edx = (self.m.r8(eax.wrapping_add(0x54E550)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54E548));
                continue;
            }
            0x54E520 => {
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x64));
                pc = 0x54E53E;
                continue;
            }
            0x54E53E => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54e580 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e580(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E580, 0);
        let mut pc = 0x54E580u32;
        loop {
            match pc {
            0x54E580 => {
                ecx = self.m.r32(esi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(ebx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(0x3474));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x34));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E5AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x54E5AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E580, 0x54E5AF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E5BB; continue; }
                pc = 0x54E5B3;
                continue;
            }
            0x54E5B3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54E5BB => {
                edx = self.m.r32(esi);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x80000;
                edx = edx.wrapping_add(0x80000);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E5DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x54E5DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E580, 0x54E5DC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54E61D; continue; }
                pc = 0x54E5E0;
                continue;
            }
            0x54E5E0 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5E0));
                ecx = self.m.r32(esi);
                fl_a = edx; fl_b = 0x40;
                edx = edx.wrapping_sub(0x40);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54E61D; continue; }
                pc = 0x54E5F5;
                continue;
            }
            0x54E5F5 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x528));
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E619);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x54E619); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E580, 0x54E619);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E5E0; continue; }
                pc = 0x54E61D;
                continue;
            }
            0x54E61D => {
                ecx = self.m.r32(esi);
                edx = self.m.r32(ebx);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x528));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E63E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x54E63E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E580, 0x54E63E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E5B3; continue; }
                pc = 0x54E646;
                continue;
            }
            0x54E646 => {
                edx = self.m.r32(esi);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ebx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x10000;
                edx = edx.wrapping_add(0x10000);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x528));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E667);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x54E667); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E580, 0x54E667);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54E6AD; continue; }
                pc = 0x54E66B;
                continue;
            }
            0x54E66B => {
                pc = 0x54E670;
                continue;
            }
            0x54E670 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5E0));
                ecx = self.m.r32(esi);
                fl_a = edx; fl_b = 0x40;
                edx = edx.wrapping_sub(0x40);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54E6AD; continue; }
                pc = 0x54E685;
                continue;
            }
            0x54E685 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x528));
                let addo = 0x10000;
                ecx = ecx.wrapping_add(0x10000);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi, (ecx));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x10000;
                ecx = ecx.wrapping_add(0x10000);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E6A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb890(&mut r) { self.gen_bt.push(0x54E6A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E580, 0x54E6A9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E670; continue; }
                pc = 0x54E6AD;
                continue;
            }
            0x54E6AD => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x54e6c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e6c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E6C0, 0);
        let mut pc = 0x54E6C0u32;
        loop {
            match pc {
            0x54E6C0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                eax = self.m.r32(edi.wrapping_add(0x3110));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0xC), (edx));
                self.m.w32(esp.wrapping_add(4), (edx));
                if fl_a == fl_b { pc = 0x54E6E4; continue; }
                pc = 0x54E6D7;
                continue;
            }
            0x54E6D7 => {
                fl_a = eax; fl_b = 0x28;
                if fl_a == fl_b { pc = 0x54E6E4; continue; }
                pc = 0x54E6DC;
                continue;
            }
            0x54E6DC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54E6E4 => {
                ecx = self.m.r32(edi.wrapping_add(0xC8));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_mul(0x238);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x2070)); fl_b = edx;
                if fl_a == fl_b { pc = 0x54E717; continue; }
                pc = 0x54E70F;
                continue;
            }
            0x54E70F => {
                fl_a = self.m.r32(eax.wrapping_add(0x2C0C)); fl_b = edx;
                if fl_a == fl_b { pc = 0x54E6DC; continue; }
                pc = 0x54E717;
                continue;
            }
            0x54E717 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x1F54)); fl_b = edx;
                if fl_a == fl_b { pc = 0x54E6DC; continue; }
                pc = 0x54E71F;
                continue;
            }
            0x54E71F => {
                eax = self.m.r32(edi.wrapping_add(0x3474));
                edx = self.m.r32(eax.wrapping_add(0x84));
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x18), (0x32));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54E744;
                continue;
            }
            0x54E744 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E74A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564730(&mut r) { self.gen_bt.push(0x54E74A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E6C0, 0x54E74A);
                ecx = self.m.r32(edi.wrapping_add(0x2948));
                esi = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                eax = (ecx & 0xFFFF);
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x2948), (ecx));
                ecx = ecx.wrapping_mul(0x19660D);
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(esi.wrapping_add(0x77C0)) as u64; if d == 0 { return Err(Gap::Insn(0x54E770)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = ecx.wrapping_add(0x3C6EF35F);
                self.m.w32(edi.wrapping_add(0x2948), (eax));
                eax = (eax & 0xFFFF);
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(esi.wrapping_add(0x77C0)) as u64; if d == 0 { return Err(Gap::Insn(0x54E794)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = esp.wrapping_add(0x1C);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E7AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54e580(&mut r) { self.gen_bt.push(0x54E7AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E6C0, 0x54E7AA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E860; continue; }
                pc = 0x54E7B2;
                continue;
            }
            0x54E7B2 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E7CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549fd0(&mut r) { self.gen_bt.push(0x54E7CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E6C0, 0x54E7CC);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E7DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549fd0(&mut r) { self.gen_bt.push(0x54E7DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E6C0, 0x54E7DA);
                let addo = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x14)));
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x9999;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54E860; continue; }
                pc = 0x54E7E5;
                continue;
            }
            0x54E7E5 => {
                ebx = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                { let v = 0x1C04; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E7FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f340(&mut r) { self.gen_bt.push(0x54E7FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E6C0, 0x54E7FD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54E80B; continue; }
                pc = 0x54E801;
                continue;
            }
            0x54E801 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0x400000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54E860; continue; }
                pc = 0x54E80B;
                continue;
            }
            0x54E80B => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                fl_a = edx; fl_b = 0x1000000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54E860; continue; }
                pc = 0x54E82E;
                continue;
            }
            0x54E82E => {
                edx = esi.wrapping_add(esi.wrapping_mul(4));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54E848; continue; }
                pc = 0x54E842;
                continue;
            }
            0x54E842 => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54E860; continue; }
                pc = 0x54E848;
                continue;
            }
            0x54E848 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(ecx, (ebx));
                self.m.w32(edx, (esi));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x10), (1));
                pc = 0x54E860;
                continue;
            }
            0x54E860 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                if fl_a != fl_b { pc = 0x54E744; continue; }
                pc = 0x54E86B;
                continue;
            }
            0x54E86B => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54e880 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e880(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E880, 0);
        let mut pc = 0x54E880u32;
        loop {
            match pc {
            0x54E880 => {
                ecx = self.m.r32(esi.wrapping_add(0x3470));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E8A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54E8A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E880, 0x54E8A1);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x2950));
                if fl_a == fl_b { pc = 0x54E8B7; continue; }
                pc = 0x54E8AD;
                continue;
            }
            0x54E8AD => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6C));
                pc = 0x54E8B7;
                continue;
            }
            0x54E8B7 => {
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x79));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54e8e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e8e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E8E0, 0);
        let mut pc = 0x54E8E0u32;
        loop {
            match pc {
            0x54E8E0 => {
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x394;
                esp = esp.wrapping_sub(0x394);
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E901);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54E901); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E8E0, 0x54E901);
                ecx = self.m.r32(esi.wrapping_add(0x3474));
                eax = self.m.r32(ecx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x54E96D; continue; }
                pc = 0x54E912;
                continue;
            }
            0x54E912 => {
                edx = (self.m.r8(eax.wrapping_add(0x54E97C)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x54E974));
                continue;
            }
            0x54E920 => {
                eax = self.m.r32(esi.wrapping_add(0x2984));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x54E949; continue; }
                pc = 0x54E92C;
                continue;
            }
            0x54E92C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x2984), (ecx));
                let addo = 0x66;
                edx = edx.wrapping_add(0x66);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0xE0), (edx));
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54E949 => {
                self.m.w32(esi.wrapping_add(0xE0), (0x6A));
                self.m.w32(esi.wrapping_add(0x293C), (ecx));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x7A));
                pc = 0x54E96D;
                continue;
            }
            0x54E96D => {
                let addo = 0x394;
                esp = esp.wrapping_add(0x394);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54e9b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54e9b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54E9B0, 0);
        let mut pc = 0x54E9B0u32;
        loop {
            match pc {
            0x54E9B0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x3474));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                ecx = ecx.wrapping_add(0xFFFFFF9B);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0x26;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a > fl_b { pc = 0x54EA44; continue; }
                pc = 0x54E9C6;
                continue;
            }
            0x54E9C6 => {
                ecx = (self.m.r8(ecx.wrapping_add(0x54EA50)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x54EA48));
                continue;
            }
            0x54E9D4 => {
                ecx = self.m.r32(eax.wrapping_add(0x84));
                eax = self.m.r32(eax.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54E9E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5496d0(&mut r) { self.gen_bt.push(0x54E9E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E9B0, 0x54E9E7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x54EA0D; continue; }
                pc = 0x54E9EB;
                continue;
            }
            0x54E9EB => {
                self.m.w32(esi.wrapping_add(0x293C), (0));
                self.m.w32(esi.wrapping_add(0x2928), (0xA));
                self.m.w32(esi.wrapping_add(0xD4), (0x64));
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
            0x54EA0D => {
                edx = self.m.r32(esi.wrapping_add(0x2980));
                eax = self.m.r32(esi.wrapping_add(0x297C));
                ecx = self.m.r32(esi.wrapping_add(0x28EC));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x24E8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EA30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_549870(&mut r) { self.gen_bt.push(0x54EA30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E9B0, 0x54EA30);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x54E9EB; continue; }
                pc = 0x54EA34;
                continue;
            }
            0x54EA34 => {
                ecx = esi.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x24E8);
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EA44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54aec0(&mut r) { self.gen_bt.push(0x54EA44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54E9B0, 0x54EA44);
                pc = 0x54EA44;
                continue;
            }
            0x54EA44 => {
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

    /// WA 0x54ea80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54ea80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54EA80, 0);
        let mut pc = 0x54EA80u32;
        loop {
            match pc {
            0x54EA80 => {
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x30));
                ebp = self.m.r32(esp.wrapping_add(0x28));
                edi = eax;
                edi = edi.wrapping_mul(0x1D0);
                let addo = self.m.r32(esi.wrapping_add(0x510));
                edi = edi.wrapping_add(self.m.r32(esi.wrapping_add(0x510)));
                fl_a = edi; fl_b = addo;
                self.m.w32(ecx.wrapping_add(4), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(ecx.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(ecx.wrapping_add(8), (edi));
                edi = ecx.wrapping_add(0x10);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x30), (eax));
                eax = self.m.r32(esp.wrapping_add(0x24));
                esi = ecx.wrapping_add(0xC);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x34), (eax));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x18), (5));
                self.m.w32(ecx.wrapping_add(0x20), (ebp));
                self.m.w32(ecx.wrapping_add(0x24), (edx));
                self.m.w32(ecx.wrapping_add(0x28), (0xF));
                self.m.w32(ecx.wrapping_add(0x38), (ebx));
                self.m.w32(ecx.wrapping_add(0x3C), (0xFFFFFFFF));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x34));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(esi, (0));
                self.m.w32(edi, (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EB0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a460(&mut r) { self.gen_bt.push(0x54EB0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EA80, 0x54EB0D);
                eax = self.m.r32(esi);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x24);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54eb20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54eb20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54EB20, 0);
        let mut pc = 0x54EB20u32;
        loop {
            match pc {
            0x54EB20 => {
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x424));
                fl_a = self.m.r32(ebx.wrapping_add(0x24E4)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a != fl_b { pc = 0x54EB51; continue; }
                pc = 0x54EB42;
                continue;
            }
            0x54EB42 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x41C;
                esp = esp.wrapping_add(0x41C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54EB51 => {
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                eax = ecx;
                eax = eax.wrapping_mul(0x1D0);
                let addo = self.m.r32(esi.wrapping_add(0x510));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x510)));
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 0x10;
                if fl_a != fl_b { pc = 0x54EB42; continue; }
                pc = 0x54EB67;
                continue;
            }
            0x54EB67 => {
                ecx = self.m.r32(eax.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                ebp = self.m.r32(esi.wrapping_add(0x528));
                ecx = ecx.wrapping_mul(0x60000);
                edi = self.m.r32(ebp.wrapping_add(0x22C));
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
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54EBA8; continue; }
                pc = 0x54EB9A;
                continue;
            }
            0x54EB9A => {
                pc = 0x54EBA0;
                continue;
            }
            0x54EBA0 => {
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x54EBA0; continue; }
                pc = 0x54EBA8;
                continue;
            }
            0x54EBA8 => {
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                eax = 0xFFFFFFF1;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(ebx.wrapping_add(0xC8));
                let addo = 0x4628;
                esi = esi.wrapping_add(0x4628);
                fl_a = esi; fl_b = addo;
                edx = 0x10;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EBCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x54EBCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EB20, 0x54EBCC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54EB42; continue; }
                pc = 0x54EBD4;
                continue;
            }
            0x54EBD4 => {
                eax = esp.wrapping_add(0x1C);
                ecx = esp.wrapping_add(0x10);
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EBE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed20(&mut r) { self.gen_bt.push(0x54EBE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EB20, 0x54EBE3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54EB42; continue; }
                pc = 0x54EBEB;
                continue;
            }
            0x54EBEB => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x54EBF0;
                continue;
            }
            0x54EBF0 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x54ED6F; continue; }
                pc = 0x54EBFA;
                continue;
            }
            0x54EBFA => {
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x90);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EC13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54EC13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EB20, 0x54EC13);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54ED6F; continue; }
                pc = 0x54EC1B;
                continue;
            }
            0x54EC1B => {
                eax = self.m.r32(esp.wrapping_add(0x90));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xC8));
                if fl_a == fl_b { pc = 0x54ED6F; continue; }
                pc = 0x54EC2E;
                continue;
            }
            0x54EC2E => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EC34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564730(&mut r) { self.gen_bt.push(0x54EC34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EB20, 0x54EC34);
                fl_a = self.m.r32(ebx.wrapping_add(0x24E4)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54ED6F; continue; }
                pc = 0x54EC49;
                continue;
            }
            0x54EC49 => {
                ebp = ebx.wrapping_add(0x20E4);
                pc = 0x54EC50;
                continue;
            }
            0x54EC50 => {
                eax = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                edi = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x84));
                edx = self.m.r32(esi.wrapping_add(0x88));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EC7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54EC7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EB20, 0x54EC7E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54ED55; continue; }
                pc = 0x54EC86;
                continue;
            }
            0x54EC86 => {
                esi = esi | 0xFFFFFFFF;
                fl_a = esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                pc = 0x54EC90;
                continue;
            }
            0x54EC90 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54EC9D; continue; }
                pc = 0x54EC94;
                continue;
            }
            0x54EC94 => {
                eax = 0xFFFFFFEC;
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54ECA2;
                continue;
            }
            0x54EC9D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = eax.wrapping_add(0x14);
                pc = 0x54ECA2;
                continue;
            }
            0x54ECA2 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x30));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (((self.m.r16(ebp) as u32) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(ebp.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x50);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54ECCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54ea80(&mut r) { self.gen_bt.push(0x54ECCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EB20, 0x54ECCA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54ED10; continue; }
                pc = 0x54ECCE;
                continue;
            }
            0x54ECCE => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54ECEC; continue; }
                pc = 0x54ECD5;
                continue;
            }
            0x54ECD5 => {
                edx = self.m.r32(esp.wrapping_add(0x434));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x34);
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54ECE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54a8f0(&mut r) { self.gen_bt.push(0x54ECE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EB20, 0x54ECE8);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54ED0B; continue; }
                pc = 0x54ECEC;
                continue;
            }
            0x54ECEC => {
                eax = self.m.r32(esp.wrapping_add(0x434));
                ecx = 0x18;
                esi = esp.wrapping_add(0x30);
                edi = eax;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(0x3C), (ecx));
                pc = 0x54ED0B;
                continue;
            }
            0x54ED0B => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                pc = 0x54ED10;
                continue;
            }
            0x54ED10 => {
                let addo = 2;
                esi = esi.wrapping_add(2);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 1;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54EC90; continue; }
                pc = 0x54ED20;
                continue;
            }
            0x54ED20 => {
                eax = self.m.r32(ebx.wrapping_add(0x3474));
                edx = self.m.r32(eax.wrapping_add(0x34));
                edi = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax.wrapping_add(0x34), (2));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                esi = self.m.r32(ebx.wrapping_add(0x3474));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54ED48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x54ED48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EB20, 0x54ED48);
                ecx = self.m.r32(ebx.wrapping_add(0x3474));
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ecx.wrapping_add(0x34), (edx));
                pc = 0x54ED55;
                continue;
            }
            0x54ED55 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 8;
                ebp = ebp.wrapping_add(8);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x24E4));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54EC50; continue; }
                pc = 0x54ED6F;
                continue;
            }
            0x54ED6F => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                esi = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54ED80;
                continue;
            }
            0x54ED80 => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54ED9E; continue; }
                pc = 0x54ED88;
                continue;
            }
            0x54ED88 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                if fl_a == 0 { pc = 0x54ED80; continue; }
                pc = 0x54ED99;
                continue;
            }
            0x54ED99 => {
                pc = 0x54EBF0;
                continue;
            }
            0x54ED9E => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x54EBF0; continue; }
                pc = 0x54EDA6;
                continue;
            }
            0x54EDA6 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = eax;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x41C;
                esp = esp.wrapping_add(0x41C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54edc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54edc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54EDC0, 0);
        let mut pc = 0x54EDC0u32;
        loop {
            match pc {
            0x54EDC0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EDEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x54EDEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EDC0, 0x54EDEB);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                edi = self.m.r32(esi.wrapping_add(0x24));
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x669D74));
                self.m.w32(esi.wrapping_add(0x20), (0xE));
                self.m.w32(esi.wrapping_add(0x630), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (0x13));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EE18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54EE18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EDC0, 0x54EE18);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x4C));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (esi));
                self.m.w32(eax, (edx));
                self.m.w32(eax.wrapping_add(4), (0x13));
                self.m.w32(edi.wrapping_add(0x4C), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54ee60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54EE60, 0);
        let mut pc = 0x54EE60u32;
        loop {
            match pc {
            0x54EE60 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x54EFE4; continue; }
                pc = 0x54EE7A;
                continue;
            }
            0x54EE7A => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x54EF1B; continue; }
                pc = 0x54EE83;
                continue;
            }
            0x54EE83 => {
                fl_a = eax; fl_b = 0x52;
                eax = eax.wrapping_sub(0x52);
                if fl_a != fl_b { pc = 0x54F0DB; continue; }
                pc = 0x54EE8C;
                continue;
            }
            0x54EE8C => {
                eax = self.m.r32(esi.wrapping_add(0x630));
                fl_a = eax; fl_b = 0x40;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F0DB; continue; }
                pc = 0x54EE9B;
                continue;
            }
            0x54EE9B => {
                ecx = eax.wrapping_add(eax.wrapping_mul(2)).wrapping_add(6);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x630));
                edx = self.m.r32(eax.wrapping_add(4));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x34), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x630));
                edx = self.m.r32(eax.wrapping_add(8));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x38), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x630));
                edx = self.m.r32(eax.wrapping_add(0xC));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x3C), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x630));
                edx = self.m.r32(eax.wrapping_add(0x10));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x40), (edx));
                edi = (((self.m.r16(eax.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                eax = (((self.m.r16(eax.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EEFE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54EEFE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EE60, 0x54EEFE);
                ecx = self.m.r32(esi.wrapping_add(0x630));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(0x44), (eax));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x630)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x630), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x630)); fl_b = addo;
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
            0x54EF1B => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                edi = self.m.r32(eax.wrapping_add(0x22C));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x630)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54EF52; continue; }
                pc = 0x54EF34;
                continue;
            }
            0x54EF34 => {
                eax = esi.wrapping_add(0x3C);
                pc = 0x54EF37;
                continue;
            }
            0x54EF37 => {
                let addo = edi;
                { let v = (self.m.r32(eax).wrapping_add(edi)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                edx = self.m.r32(eax);
                ebx = self.m.r32(eax.wrapping_sub(4));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_sub(0xC)).wrapping_add(ebx)); self.m.w32(eax.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_sub(0xC)); fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_sub(8)).wrapping_add(edx)); self.m.w32(eax.wrapping_sub(8), v); }
                fl_a = self.m.r32(eax.wrapping_sub(8)); fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x630));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54EF37; continue; }
                pc = 0x54EF52;
                continue;
            }
            0x54EF52 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x630)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54F0DB; continue; }
                pc = 0x54EF60;
                continue;
            }
            0x54EF60 => {
                edi = esi.wrapping_add(0x44);
                pc = 0x54EF63;
                continue;
            }
            0x54EF63 => {
                eax = (((self.m.r16(edi.wrapping_sub(0xE)) as u32) as u16 as i16 as i32) as u32);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(edi.wrapping_sub(0x12)) as u32) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54EF7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54EF7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EE60, 0x54EF7A);
                ecx = (((self.m.r16(edi.wrapping_sub(0xE)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54EF9C; continue; }
                pc = 0x54EF89;
                continue;
            }
            0x54EF89 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54EF92; continue; }
                pc = 0x54EF8D;
                continue;
            }
            0x54EF8D => {
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a == fl_b { pc = 0x54EF9C; continue; }
                pc = 0x54EF92;
                continue;
            }
            0x54EF92 => {
                self.m.w32(edi, (eax));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0x18;
                edi = edi.wrapping_add(0x18);
                fl_a = edi; fl_b = addo;
                pc = 0x54EFD3;
                continue;
            }
            0x54EF9C => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x630)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x630), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x630)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x630));
                eax = eax.wrapping_add(eax.wrapping_mul(2)).wrapping_add(6);
                ecx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(8)));
                eax = esi.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(edi.wrapping_sub(0x14), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edi.wrapping_sub(0x10), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edi.wrapping_sub(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(edi.wrapping_sub(8), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edi.wrapping_sub(4), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(edi, (edx));
                pc = 0x54EFD3;
                continue;
            }
            0x54EFD3 => {
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x630));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54EF63; continue; }
                pc = 0x54EFDB;
                continue;
            }
            0x54EFDB => {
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
            0x54EFE4 => {
                fl_a = self.m.r32(esi.wrapping_add(0x630)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54F0DB; continue; }
                pc = 0x54EFF9;
                continue;
            }
            0x54EFF9 => {
                edi = esi.wrapping_add(0x3C);
                pc = 0x54F000;
                continue;
            }
            0x54F000 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x8154));
                eax = self.m.r32(edi.wrapping_sub(4));
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebx = eax;
                eax = self.m.r32(edi);
                let addo = self.m.r32(edi.wrapping_sub(0xC));
                ebx = ebx.wrapping_add(self.m.r32(edi.wrapping_sub(0xC)));
                fl_a = ebx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(ecx.wrapping_add(0x8154)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(edi.wrapping_sub(8));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_sub(8)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = ebx;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F048);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54F048); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EE60, 0x54F048);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54F08A; continue; }
                pc = 0x54F057;
                continue;
            }
            0x54F057 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54F061; continue; }
                pc = 0x54F05B;
                continue;
            }
            0x54F05B => {
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54F08A; continue; }
                pc = 0x54F061;
                continue;
            }
            0x54F061 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(8), (eax));
                eax = self.m.r32(edi.wrapping_add(4));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x60000;
                ecx = ecx.wrapping_add(0x60000);
                fl_a = ecx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edx.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F088);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541ed0(&mut r) { self.gen_bt.push(0x54F088); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54EE60, 0x54F088);
                pc = 0x54F0C1;
                continue;
            }
            0x54F08A => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x630)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x630), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x630)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x630));
                eax = eax.wrapping_add(eax.wrapping_mul(2)).wrapping_add(6);
                ecx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(8)));
                eax = esi.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(edi.wrapping_sub(0xC), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(edi.wrapping_sub(8), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edi.wrapping_sub(4), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(edi, (edx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(4), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(edi.wrapping_add(8), (edx));
                pc = 0x54F0C1;
                continue;
            }
            0x54F0C1 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x18;
                edi = edi.wrapping_add(0x18);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x630));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54F000; continue; }
                pc = 0x54F0DB;
                continue;
            }
            0x54F0DB => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f0f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f0f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F0F0, 0);
        let mut pc = 0x54F0F0u32;
        loop {
            match pc {
            0x54F0F0 => {
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F0FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x54F0FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F0F0, 0x54F0FB);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edi.wrapping_add(0x10));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (0x669D90));
                self.m.w32(esi.wrapping_add(0x20), (0x10));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x72F8)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x72F8), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72F8)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x38), (ecx));
                self.m.w32(esi.wrapping_add(0x30), (ecx));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(0x40), (edx));
                edx = self.m.r32(edi);
                self.m.w32(esi.wrapping_add(0x3C), (eax));
                eax = self.m.r32(edi.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x34), (ecx));
                ecx = self.m.r32(edi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x44), (edx));
                edx = self.m.r32(edi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x48), (eax));
                self.m.w32(esi.wrapping_add(0x4C), (ecx));
                self.m.w32(esi.wrapping_add(0x50), (edx));
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f150 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f150(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F150, 0);
        let mut pc = 0x54F150u32;
        loop {
            match pc {
            0x54F150 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi, (0x669D90));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(eax.wrapping_add(0x72F8)).wrapping_add(0xFFFFFFFF)); self.m.w32(eax.wrapping_add(0x72F8), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72F8)); fl_b = addo;
                self.m.w32(esi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F16E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x54F16E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F150, 0x54F16E);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x54F17E; continue; }
                pc = 0x54F175;
                continue;
            }
            0x54F175 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F17B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x54F17B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F150, 0x54F17B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x54F17E;
                continue;
            }
            0x54F17E => {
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F190, 0);
        let mut pc = 0x54F190u32;
        loop {
            match pc {
            0x54F190 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x54F2F7; continue; }
                pc = 0x54F1AA;
                continue;
            }
            0x54F1AA => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x54F364; continue; }
                pc = 0x54F1B3;
                continue;
            }
            0x54F1B3 => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x48)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x48), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = addo;
                edi = self.m.r32(esi.wrapping_add(0x4C));
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x44)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x44), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x528));
                edx = self.m.r32(edx.wrapping_add(0x22C));
                ebx = self.m.r32(esi.wrapping_add(0x44));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x38)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x38)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x38));
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                self.m.w32(esi.wrapping_add(0x50), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F223; continue; }
                pc = 0x54F1EB;
                continue;
            }
            0x54F1EB => {
                eax = self.m.r32(esi.wrapping_add(0x48));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54F237; continue; }
                pc = 0x54F1FD;
                continue;
            }
            0x54F1FD => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F212);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x54F212); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F190, 0x54F212);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54F223; continue; }
                pc = 0x54F216;
                continue;
            }
            0x54F216 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F223);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546eb0(&mut r) { self.gen_bt.push(0x54F223); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F190, 0x54F223);
                pc = 0x54F223;
                continue;
            }
            0x54F223 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F22E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54F22E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F190, 0x54F22E);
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
            0x54F237 => {
                eax = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x30)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 0x10000;
                self.m.w32(esi.wrapping_add(0x34), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54F364; continue; }
                pc = 0x54F26D;
                continue;
            }
            0x54F26D => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54F270;
                continue;
            }
            0x54F270 => {
                ecx = self.m.r32(esi.wrapping_add(0x44));
                eax = self.m.r32(esi.wrapping_add(0x38));
                edx = self.m.r32(esi.wrapping_add(0x48));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = 0x267;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x72EC));
                ecx = ecx.wrapping_mul(0x19660D);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x72EC), (ecx));
                edx = (ecx & 0xFFFF);
                eax = 0x51EB851F;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (5 - 1)) & 1;
                edx = (edx >> (5 & 31));
                fl_a = edx; fl_b = 0;
                let addo = 0x666;
                edx = edx.wrapping_add(0x666);
                fl_a = edx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x18), (0x80065));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F2DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547490(&mut r) { self.gen_bt.push(0x54F2DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F190, 0x54F2DE);
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x30)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x30), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x30)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F270; continue; }
                pc = 0x54F2EE;
                continue;
            }
            0x54F2EE => {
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
            0x54F2F7 => {
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(ebx.wrapping_add(0x8154));
                eax = self.m.r32(esi.wrapping_add(0x50));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x3C));
                let addo = self.m.r32(esi.wrapping_add(0x48));
                ecx = ecx.wrapping_add(self.m.r32(esi.wrapping_add(0x48)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x38));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x38)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = eax;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F364; continue; }
                pc = 0x54F330;
                continue;
            }
            0x54F330 => {
                edx = ecx;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F364; continue; }
                pc = 0x54F33D;
                continue;
            }
            0x54F33D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x40));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x4C));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x44));
                eax = eax.wrapping_add(self.m.r32(esi.wrapping_add(0x44)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx;
                ecx = self.m.r32(ebx.wrapping_add(0x524));
                { let v = 0x90000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F364);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x54F364); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F190, 0x54F364);
                pc = 0x54F364;
                continue;
            }
            0x54F364 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F370, 0);
        let mut pc = 0x54F370u32;
        loop {
            match pc {
            0x54F370 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x30), (1) as u8);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f380 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f380(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F380, 0);
        let mut pc = 0x54F380u32;
        loop {
            match pc {
            0x54F380 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x30), (0) as u8);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f390 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F390, 0);
        let mut pc = 0x54F390u32;
        loop {
            match pc {
            0x54F390 => {
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x30;
                ecx = ecx.wrapping_add(0x30);
                fl_a = ecx; fl_b = addo;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F39D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54F39D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F390, 0x54F39D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f3b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f3b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F3B0, 0);
        let mut pc = 0x54F3B0u32;
        loop {
            match pc {
            0x54F3B0 => {
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x30;
                ecx = ecx.wrapping_add(0x30);
                fl_a = ecx; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F3BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54F3BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F3B0, 0x54F3BD);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f3d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f3d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F3D0, 0);
        let mut pc = 0x54F3D0u32;
        loop {
            match pc {
            0x54F3D0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F3FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x54F3FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F3D0, 0x54F3FD);
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx.wrapping_add(0x30);
                self.m.w32(esp.wrapping_add(0x18), (esi));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx, (0x669DAC));
                self.m.w32(ebx.wrapping_add(0x20), (7));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F41C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54F41C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F3D0, 0x54F41C);
                eax = self.m.r32(ebx.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x1C), (edi));
                self.m.w32(ebx.wrapping_add(0x18), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F42F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5406a0(&mut r) { self.gen_bt.push(0x54F42F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F3D0, 0x54F42F);
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x54f450 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f450(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F450, 0);
        let mut pc = 0x54F450u32;
        loop {
            match pc {
            0x54F450 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F45E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x54F45E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F450, 0x54F45E);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (7) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 0x30;
                edi = edi.wrapping_add(0x30);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x64;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F48C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x54F48C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F450, 0x54F48C);
                eax = edi.wrapping_sub(0x63);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f4a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F4A0, 0);
        let mut pc = 0x54F4A0u32;
        loop {
            match pc {
            0x54F4A0 => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = 0x62;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F4B0; continue; }
                pc = 0x54F4A9;
                continue;
            }
            0x54F4A9 => {
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x30)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x54F4B9; continue; }
                pc = 0x54F4B0;
                continue;
            }
            0x54F4B0 => {
                self.m.w32(esp.wrapping_add(8), (eax));
                pc = 0x562F30;
                continue;
            }
            0x54F4B9 => {
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x562F30 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x10));
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x562F40;
                continue;
            }
            0x562F40 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x562F53; continue; }
                pc = 0x562F44;
                continue;
            }
            0x562F44 => {
                ecx = self.m.r32(edi.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562F40; continue; }
                pc = 0x562F51;
                continue;
            }
            0x562F51 => {
                pc = 0x562F57;
                continue;
            }
            0x562F53 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562F99; continue; }
                pc = 0x562F57;
                continue;
            }
            0x562F57 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x562F61;
                continue;
            }
            0x562F61 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562F74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x562F74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F4A0, 0x562F74);
                eax = self.m.r32(edi.wrapping_add(0x10));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x562F80;
                continue;
            }
            0x562F80 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x562F93; continue; }
                pc = 0x562F84;
                continue;
            }
            0x562F84 => {
                ecx = self.m.r32(edi.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562F80; continue; }
                pc = 0x562F91;
                continue;
            }
            0x562F91 => {
                pc = 0x562F61;
                continue;
            }
            0x562F93 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x562F61; continue; }
                pc = 0x562F97;
                continue;
            }
            0x562F97 => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x562F99;
                continue;
            }
            0x562F99 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f4c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f4c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F4C0, 0);
        let mut pc = 0x54F4C0u32;
        loop {
            match pc {
            0x54F4C0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60ABD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F4F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5625a0(&mut r) { self.gen_bt.push(0x54F4F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F4C0, 0x54F4F0);
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(ebp, (0x669DD8));
                self.m.w32(ebp.wrapping_add(0x20), (0x18));
                fl_a = self.m.r32(ebx.wrapping_add(0x1C)); fl_b = eax;
                if fl_a != fl_b { pc = 0x54F54D; continue; }
                pc = 0x54F509;
                continue;
            }
            0x54F509 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x34;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F546; continue; }
                pc = 0x54F518;
                continue;
            }
            0x54F518 => {
                { let v = 0x716; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F52C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x54F52C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F4C0, 0x54F52C);
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F541);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54F541); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F4C0, 0x54F541);
                pc = 0x54F665;
                continue;
            }
            0x54F546 => {
                self.m.w32(ebx.wrapping_add(0x1C), (1));
                pc = 0x54F54D;
                continue;
            }
            0x54F54D => {
                esi = ebx;
                edi = ebp.wrapping_add(0x78);
                ecx = 0xC;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebx);
                self.m.w32(ebp.wrapping_add(0x40), (ecx));
                edx = self.m.r32(ebx.wrapping_add(4));
                self.m.w32(ebp.wrapping_add(0x54), (eax));
                self.m.w32(ebp.wrapping_add(0x58), (eax));
                self.m.w32(ebp.wrapping_add(0x44), (edx));
                ecx = self.m.r32(ebx.wrapping_add(8));
                self.m.w32(ebp.wrapping_add(0x48), (ecx));
                edx = self.m.r32(ebx.wrapping_add(0xC));
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(ebp.wrapping_add(0x30), (eax));
                self.m.w32(ebp.wrapping_add(0x5C), (eax));
                self.m.w32(ebp.wrapping_add(0x4C), (edx));
                self.m.w32(ebp.wrapping_add(0x34), (0xFFFF));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x38), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                esi = self.m.r32(ebx.wrapping_add(0x1C));
                esi = esi.wrapping_mul(0x32);
                eax = 0x3E80000;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x54F5DD)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x60), (ebx));
                self.m.w32(ebp.wrapping_add(0x50), (ebx));
                self.m.w32(ebp.wrapping_add(0x68), (ebx));
                esi = eax;
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x3C), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = 1;
                self.m.w32(ebp.wrapping_add(0x64), (ecx));
                self.m.w32(ebp.wrapping_add(0x6C), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(ebp.wrapping_add(0x70), (edx));
                edx = self.m.r32(eax.wrapping_add(0x7304));
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xA8), (edx));
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x7304)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0x7304), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7304)); fl_b = addo;
                esi = ebp;
                self.m.w32(ebp.wrapping_add(0xAC), (ebx));
                self.m.w8(ebp.wrapping_add(0xB0), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0xB1), (0xFF) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F651);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f7d0(&mut r) { self.gen_bt.push(0x54F651); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F4C0, 0x54F651);
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x54F65D; continue; }
                pc = 0x54F655;
                continue;
            }
            0x54F655 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(0xB4)) as u32)) & 0xFF);
                pc = 0x54F65F;
                continue;
            }
            0x54F65D => {
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x54F65F;
                continue;
            }
            0x54F65F => {
                self.m.w8(ebp.wrapping_add(0xB4), ((eax & 0xFF)) as u8);
                pc = 0x54F665;
                continue;
            }
            0x54F665 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F680, 0);
        let mut pc = 0x54F680u32;
        loop {
            match pc {
            0x54F680 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x74));
                self.m.w32(esi, (0x669DD8));
                edx = self.m.r32(eax.wrapping_add(0x518));
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4))); fl_b = esi;
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                if fl_a != fl_b { pc = 0x54F6A3; continue; }
                pc = 0x54F69D;
                continue;
            }
            0x54F69D => {
                self.m.w32(eax, (0));
                pc = 0x54F6A3;
                continue;
            }
            0x54F6A3 => {
                ecx = esi;
                self.m.w32(esi, (0x669D1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F6B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x54F6B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F680, 0x54F6B0);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x54F6C0; continue; }
                pc = 0x54F6B7;
                continue;
            }
            0x54F6B7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F6BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x54F6BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F680, 0x54F6BD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x54F6C0;
                continue;
            }
            0x54F6C0 => {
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

    /// WA 0x54f6d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f6d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F6D0, 0);
        let mut pc = 0x54F6D0u32;
        loop {
            match pc {
            0x54F6D0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F6D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x54F6D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F6D0, 0x54F6D9);
                self.m.w32(esi, (0x669DD8));
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edi);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x29;
                edx = esi.wrapping_add(0x30);
                self.m.w32(edi.wrapping_add(0xC), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F717; continue; }
                pc = 0x54F705;
                continue;
            }
            0x54F705 => {
                { let v = 0x74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F70E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x54F70E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F6D0, 0x54F70E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x74;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x74)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x54F727;
                continue;
            }
            0x54F717 => {
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F720);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x54F720); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F6D0, 0x54F720);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x78;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x78)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x54F727;
                continue;
            }
            0x54F727 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x518));
                eax = self.m.r32(esi.wrapping_add(0x74));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (esi));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7304));
                ecx = ecx & 0xFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xA8), (ecx));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x7304)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x7304), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7304)); fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xAC), (eax));
                self.m.w8(esi.wrapping_add(0xB0), ((eax & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(0xB4), ((eax & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(0xB1), (0xFF) as u8);
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54f770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F770, 0);
        let mut pc = 0x54F770u32;
        loop {
            match pc {
            0x54F770 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F77E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562710(&mut r) { self.gen_bt.push(0x54F77E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F770, 0x54F77E);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (2) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0x18) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0x30;
                edi = edi.wrapping_add(0x30);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x29;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x74;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54F7BB; continue; }
                pc = 0x54F7B6;
                continue;
            }
            0x54F7B6 => {
                edi = 0x78;
                pc = 0x54F7BB;
                continue;
            }
            0x54F7BB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F7C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x54F7C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F770, 0x54F7C0);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x54f7d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f7d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F7D0, 0);
        let mut pc = 0x54F7D0u32;
        loop {
            match pc {
            0x54F7D0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD994));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if fl_a == 0 { pc = 0x54F81C; continue; }
                pc = 0x54F7F3;
                continue;
            }
            0x54F7F3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x518));
                pc = 0x54F800;
                continue;
            }
            0x54F800 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if fl_a == fl_b { pc = 0x54F87D; continue; }
                pc = 0x54F805;
                continue;
            }
            0x54F805 => {
                ebx = ebp;
                ebx = self.m.r32(ebx.wrapping_add(0x24));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0xD994));
                if fl_a < fl_b { pc = 0x54F800; continue; }
                pc = 0x54F818;
                continue;
            }
            0x54F818 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x54F81C;
                continue;
            }
            0x54F81C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x54F85C; continue; }
                pc = 0x54F822;
                continue;
            }
            0x54F822 => {
                edx = ebp;
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD994));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x518));
                pc = 0x54F837;
                continue;
            }
            0x54F837 => {
                fl_a = edi & edi; fl_b = 0;
                ecx = self.m.r32(edx);
                ecx = self.m.r32(ecx.wrapping_add(0x70));
                if (fl_a as i32) < 0 { pc = 0x54F84A; continue; }
                pc = 0x54F840;
                continue;
            }
            0x54F840 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0xC));
                ebx = self.m.r32(esp.wrapping_add(0x18));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F850; continue; }
                pc = 0x54F84A;
                continue;
            }
            0x54F84A => {
                edi = eax;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x54F850;
                continue;
            }
            0x54F850 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if fl_a < fl_b { pc = 0x54F837; continue; }
                pc = 0x54F85C;
                continue;
            }
            0x54F85C => {
                edx = self.m.r32(ebp.wrapping_add(0x518));
                fl_a = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4))); fl_b = ebx;
                eax = edx.wrapping_add(edi.wrapping_mul(4));
                if fl_a == fl_b { pc = 0x54F89E; continue; }
                pc = 0x54F86A;
                continue;
            }
            0x54F86A => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54F8E5; continue; }
                pc = 0x54F870;
                continue;
            }
            0x54F870 => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F87B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54F87B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F7D0, 0x54F87B);
                pc = 0x54F8E5;
                continue;
            }
            0x54F87D => {
                ecx = self.m.r32(ebp.wrapping_add(0x518));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)), (esi));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x5CC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x70), (ecx));
                self.m.w32(esi.wrapping_add(0x74), (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54F89E => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x3C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F8DE; continue; }
                pc = 0x54F8AA;
                continue;
            }
            0x54F8AA => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0xB1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x54F8BC; continue; }
                pc = 0x54F8B3;
                continue;
            }
            0x54F8B3 => {
                self.m.w8(ebx.wrapping_add(0xB0), (1) as u8);
                pc = 0x54F8E5;
                continue;
            }
            0x54F8BC => {
                fl_a = self.m.r32(ebx.wrapping_add(0x34)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54F8E5; continue; }
                pc = 0x54F8C2;
                continue;
            }
            0x54F8C2 => {
                ecx = (((self.m.r16(ebx.wrapping_add(0x46)) as u32) as u16 as i16 as i32) as u32);
                fl_a = ecx; fl_b = self.m.r32(ebp.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F8E5; continue; }
                pc = 0x54F8CE;
                continue;
            }
            0x54F8CE => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F8DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54F8DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F7D0, 0x54F8DE);
                pc = 0x54F8DE;
                continue;
            }
            0x54F8DE => {
                self.m.w32(ebx.wrapping_add(0x34), (0));
                pc = 0x54F8E5;
                continue;
            }
            0x54F8E5 => {
                fl_a = ebx & ebx; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x518));
                self.m.w32(edx.wrapping_add(edi.wrapping_mul(4)), (esi));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x74), (edi));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(esi.wrapping_add(0x70), (ecx));
                if fl_a == 0 { pc = 0x54F92D; continue; }
                pc = 0x54F904;
                continue;
            }
            0x54F904 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0xB0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x54F92D; continue; }
                pc = 0x54F90D;
                continue;
            }
            0x54F90D => {
                eax = (eax & !0xFF) | (((self.m.r8(ebx.wrapping_add(0xB1)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x54F92D; continue; }
                pc = 0x54F917;
                continue;
            }
            0x54F917 => {
                edx = self.m.r32(esi);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esi.wrapping_add(0xB1), ((eax & 0xFF)) as u8);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F92D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54F92D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F7D0, 0x54F92D);
                pc = 0x54F92D;
                continue;
            }
            0x54F92D => {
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

    /// WA 0x54f940 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54f940(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54F940, 0);
        let mut pc = 0x54F940u32;
        loop {
            match pc {
            0x54F940 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6F0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x17);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54F96F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x54F96F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F940, 0x54F96F);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                edx = (((self.m.r16(edi.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                ebx = (((self.m.r16(edi.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(edi.wrapping_add(0x10)));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebp = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x188;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54F9E3; continue; }
                pc = 0x54F9BB;
                continue;
            }
            0x54F9BB => {
                fl_a = ebp; fl_b = 0xFFFF8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54F9D6; continue; }
                pc = 0x54F9C3;
                continue;
            }
            0x54F9C3 => {
                ebp = 0xFFFF8000;
                self.m.w32(esp.wrapping_add(0xC), (0));
                self.m.w32(esp.wrapping_add(8), (ebx));
                pc = 0x54F9F5;
                continue;
            }
            0x54F9D6 => {
                fl_a = ebp; fl_b = 0x7FFF;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54F9E3; continue; }
                pc = 0x54F9DE;
                continue;
            }
            0x54F9DE => {
                ebp = 0x7FFF;
                pc = 0x54F9E3;
                continue;
            }
            0x54F9E3 => {
                self.m.w32(esp.wrapping_add(0xC), (0));
                self.m.w32(esp.wrapping_add(8), (ebx));
                pc = 0x54F9F5;
                continue;
            }
            0x54F9F1 => {
                ebx = self.m.r32(esp.wrapping_add(8));
                pc = 0x54F9F5;
                continue;
            }
            0x54F9F5 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x188;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54FA14; continue; }
                pc = 0x54FA07;
                continue;
            }
            0x54FA07 => {
                fl_a = ebx; fl_b = 0xFFFF8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54FA14; continue; }
                pc = 0x54FA0F;
                continue;
            }
            0x54FA0F => {
                ebx = 0xFFFF8000;
                pc = 0x54FA14;
                continue;
            }
            0x54FA14 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x28));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FA21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54FA21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F940, 0x54FA21);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54FA8C; continue; }
                pc = 0x54FA25;
                continue;
            }
            0x54FA25 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(8)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(8), v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 6;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54F9F1; continue; }
                pc = 0x54FA3A;
                continue;
            }
            0x54FA3A => {
                edx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x10), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FA4C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54FA4C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F940, 0x54FA4C);
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FA5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54FA5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F940, 0x54FA5B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (1));
                if fl_a == 0 { pc = 0x54FA7B; continue; }
                pc = 0x54FA6E;
                continue;
            }
            0x54FA6E => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54FA75;
                continue;
            }
            0x54FA75 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FA7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x54FA7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F940, 0x54FA7B);
                pc = 0x54FA7B;
                continue;
            }
            0x54FA7B => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54FA8C => {
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi, (ebp));
                self.m.w32(edi.wrapping_add(4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FAA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x54FAA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F940, 0x54FAA1);
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FAB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x54FAB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54F940, 0x54FAB0);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (0));
                if fl_a == 0 { pc = 0x54FA7B; continue; }
                pc = 0x54FAC3;
                continue;
            }
            0x54FAC3 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54FA75;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54fad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54fad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54FAD0, 0);
        let mut pc = 0x54FAD0u32;
        loop {
            match pc {
            0x54FAD0 => {
                fl_a = esp; fl_b = 0x424;
                esp = esp.wrapping_sub(0x424);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x54FD2B; continue; }
                pc = 0x54FAE6;
                continue;
            }
            0x54FAE6 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                let addo = 0xD924;
                eax = eax.wrapping_add(0xD924);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0xA4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54FB12; continue; }
                pc = 0x54FAFF;
                continue;
            }
            0x54FAFF => {
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x462C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x54FB1A;
                continue;
            }
            0x54FB12 => {
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                pc = 0x54FB1A;
                continue;
            }
            0x54FB1A => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                eax = ecx;
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                let addo = 0x50000;
                eax = eax.wrapping_add(0x50000);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54FB40;
                continue;
            }
            0x54FB40 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54FB53; continue; }
                pc = 0x54FB44;
                continue;
            }
            0x54FB44 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                edi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x54FB40; continue; }
                pc = 0x54FB51;
                continue;
            }
            0x54FB51 => {
                pc = 0x54FB60;
                continue;
            }
            0x54FB53 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x54FD2B; continue; }
                pc = 0x54FB5B;
                continue;
            }
            0x54FB5B => {
                pc = 0x54FB60;
                continue;
            }
            0x54FB60 => {
                ecx = self.m.r32(edi.wrapping_add(0x30));
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax & 0x2003C; fl_b = 0;
                if fl_a == 0 { pc = 0x54FBDF; continue; }
                pc = 0x54FB71;
                continue;
            }
            0x54FB71 => {
                ecx = self.m.r32(edi.wrapping_add(0x84));
                eax = self.m.r32(esi.wrapping_add(0x40));
                ebp = self.m.r32(edi.wrapping_add(0x88));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54FBDF; continue; }
                pc = 0x54FB91;
                continue;
            }
            0x54FB91 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54FBDF; continue; }
                pc = 0x54FBA1;
                continue;
            }
            0x54FBA1 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54FC1D; continue; }
                pc = 0x54FBA8;
                continue;
            }
            0x54FBA8 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x48));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FBB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54FBB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FAD0, 0x54FBB1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54FC19; continue; }
                pc = 0x54FBB5;
                continue;
            }
            0x54FBB5 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C)); fl_b = edx;
                if fl_a != fl_b { pc = 0x54FBD4; continue; }
                pc = 0x54FBCB;
                continue;
            }
            0x54FBCB => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x38)) as u32)) & 0xFF);
                pc = 0x54FBDB;
                continue;
            }
            0x54FBD4 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x39)) as u32)) & 0xFF);
                pc = 0x54FBDB;
                continue;
            }
            0x54FBDB => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a < fl_b { pc = 0x54FC19; continue; }
                pc = 0x54FBDF;
                continue;
            }
            0x54FBDF => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x54FBF0;
                continue;
            }
            0x54FBF0 => {
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x54FC06; continue; }
                pc = 0x54FBF4;
                continue;
            }
            0x54FBF4 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                edi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x54FBF0; continue; }
                pc = 0x54FC01;
                continue;
            }
            0x54FC01 => {
                pc = 0x54FB60;
                continue;
            }
            0x54FC06 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x54FB60; continue; }
                pc = 0x54FC0E;
                continue;
            }
            0x54FC0E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x424;
                esp = esp.wrapping_add(0x424);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x54FC19 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x54FC1D;
                continue;
            }
            0x54FC1D => {
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x40));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0x40)));
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(0x44));
                ebp = ebp.wrapping_sub(self.m.r32(esi.wrapping_add(0x44)));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                fl_a = ebp; fl_b = 0x80000;
                ebp = ebp.wrapping_sub(0x80000);
                ecx = esp.wrapping_add(0x18);
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                edx = self.m.r32(eax.wrapping_add(0x5C4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FC41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54FC41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FAD0, 0x54FC41);
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x40));
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                self.m.w32(esp.wrapping_add(0x28), (1));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFF6668;
                fl_a = eax; fl_b = 0;
                let addo = 0x4CCC;
                eax = eax.wrapping_add(0x4CCC);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x44));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = self.m.r32(esi.wrapping_add(0x48));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0xA4));
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0xB4)) as u32)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x44), ((eax & 0xFF)) as u8);
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                self.m.w32(esp.wrapping_add(0x48), (edx));
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = 0x4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FCCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54FCCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FAD0, 0x54FCCF);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = eax & 0x7F;
                fl_a = eax; fl_b = 0;
                let addo = 0x64;
                eax = eax.wrapping_add(0x64);
                fl_a = eax; fl_b = addo;
                { let v = 0x261; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x60), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FD04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54fd40(&mut r) { self.gen_bt.push(0x54FD04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FAD0, 0x54FD04);
                fl_a = self.m.r32(esi.wrapping_add(0xA0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x54FD2B; continue; }
                pc = 0x54FD0D;
                continue;
            }
            0x54FD0D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD99C)) as u32);
                edx = edx.wrapping_mul(self.m.r32(esi.wrapping_add(0x3C)));
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x34)).wrapping_sub(edx)); self.m.w32(esi.wrapping_add(0x34), v); }
                edx = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FD2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x54FD2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FAD0, 0x54FD2B);
                pc = 0x54FD2B;
                continue;
            }
            0x54FD2B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x424;
                esp = esp.wrapping_add(0x424);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54fd40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54fd40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54FD40, 0);
        let mut pc = 0x54FD40u32;
        loop {
            match pc {
            0x54FD40 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                eax = self.m.r32(esi.wrapping_add(0x40));
                ecx = self.m.r32(esi.wrapping_add(0x44));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(8), (0x10FF00));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) <= 0 { pc = 0x54FE0A; continue; }
                pc = 0x54FD6B;
                continue;
            }
            0x54FD6B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x54FD70;
                continue;
            }
            0x54FD70 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                edx = (ecx & 0xFFFF);
                eax = 0x51EB851F;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (6 - 1)) & 1;
                edx = (edx >> (6 & 31));
                fl_a = edx; fl_b = 0;
                let addo = 0x20C;
                edx = edx.wrapping_add(0x20C);
                fl_a = edx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x24), (ebp));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FE00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547490(&mut r) { self.gen_bt.push(0x54FE00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FD40, 0x54FE00);
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x54FD70; continue; }
                pc = 0x54FE09;
                continue;
            }
            0x54FE09 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x54FE0A;
                continue;
            }
            0x54FE0A => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x54fe20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_54fe20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x54FE20, 0);
        let mut pc = 0x54FE20u32;
        loop {
            match pc {
            0x54FE20 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = ebx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                if fl_a != fl_b { pc = 0x54FE63; continue; }
                pc = 0x54FE37;
                continue;
            }
            0x54FE37 => {
                fl_a = self.m.r32(esi.wrapping_add(0x4C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x54FE63; continue; }
                pc = 0x54FE3C;
                continue;
            }
            0x54FE3C => {
                eax = (((self.m.r16(esi.wrapping_add(0x46)) as u32) as u16 as i16 as i32) as u32);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x28));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (((self.m.r16(esi.wrapping_add(0x42)) as u32) as u16 as i16 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FE50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54FE50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FE20, 0x54FE50);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x54FE63; continue; }
                pc = 0x54FE54;
                continue;
            }
            0x54FE54 => {
                self.m.w32(esi.wrapping_add(0x4C), (ebx));
                self.m.w32(esi.wrapping_add(0x48), (ebx));
                pc = 0x54FE5A;
                continue;
            }
            0x54FE5A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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
            0x54FE63 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54FE7E; continue; }
                pc = 0x54FE78;
                continue;
            }
            0x54FE78 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x54FE7E;
                continue;
            }
            0x54FE7E => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54FE8F; continue; }
                pc = 0x54FE89;
                continue;
            }
            0x54FE89 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x54FE8F;
                continue;
            }
            0x54FE8F => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(ecx.wrapping_add(0x230));
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x48)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x48), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x528));
                edx = self.m.r32(ecx.wrapping_add(0x22C));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                { let v = (self.m.r32(esi.wrapping_add(0x4C)).wrapping_add(edx)); self.m.w32(esi.wrapping_add(0x4C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x4C)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x48)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x48), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x48)); fl_b = addo;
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
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x4C)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x4C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x4C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x48));
                ecx = 0xE666;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x48), (eax));
                eax = self.m.r32(esi.wrapping_add(0x4C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = ecx;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x4C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54FF7E; continue; }
                pc = 0x54FF43;
                continue;
            }
            0x54FF43 => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x48));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x54FF5B; continue; }
                pc = 0x54FF59;
                continue;
            }
            0x54FF59 => {
                eax = ecx;
                pc = 0x54FF5B;
                continue;
            }
            0x54FF5B => {
                fl_a = eax; fl_b = 2;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54FF76; continue; }
                pc = 0x54FF60;
                continue;
            }
            0x54FF60 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xFFDC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54FF6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x54FF6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FE20, 0x54FF6B);
                fl_a = eax; fl_b = 0x28F;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54FF7E; continue; }
                pc = 0x54FF76;
                continue;
            }
            0x54FF76 => {
                self.m.w32(esp.wrapping_add(0xC), (0x28F));
                pc = 0x54FF7E;
                continue;
            }
            0x54FF7E => {
                edx = self.m.r32(esi.wrapping_add(0x40));
                eax = self.m.r32(esi.wrapping_add(0x44));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x54FF8C;
                continue;
            }
            0x54FF8C => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x188;
                eax = self.m.r32(esi.wrapping_add(0x48));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x55000C; continue; }
                pc = 0x54FFA1;
                continue;
            }
            0x54FFA1 => {
                ecx = self.m.r32(esi.wrapping_add(0x40));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                ebp = ecx.wrapping_add(eax.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x54FFC5; continue; }
                pc = 0x54FFB4;
                continue;
            }
            0x54FFB4 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54FFC3; continue; }
                pc = 0x54FFB8;
                continue;
            }
            0x54FFB8 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54FFC3; continue; }
                pc = 0x54FFBC;
                continue;
            }
            0x54FFBC => {
                ebp = 0x80000000;
                pc = 0x54FFD4;
                continue;
            }
            0x54FFC3 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x54FFC5;
                continue;
            }
            0x54FFC5 => {
                if (fl_a as i32) <= 0 { pc = 0x54FFD4; continue; }
                pc = 0x54FFC7;
                continue;
            }
            0x54FFC7 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54FFD4; continue; }
                pc = 0x54FFCB;
                continue;
            }
            0x54FFCB => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54FFD4; continue; }
                pc = 0x54FFCF;
                continue;
            }
            0x54FFCF => {
                ebp = 0x7FFFFFFF;
                pc = 0x54FFD4;
                continue;
            }
            0x54FFD4 => {
                eax = self.m.r32(esi.wrapping_add(0x4C));
                ecx = self.m.r32(esi.wrapping_add(0x44));
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edi = ecx.wrapping_add(eax.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x54FFFB; continue; }
                pc = 0x54FFEA;
                continue;
            }
            0x54FFEA => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x54FFF9; continue; }
                pc = 0x54FFEE;
                continue;
            }
            0x54FFEE => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x54FFF9; continue; }
                pc = 0x54FFF2;
                continue;
            }
            0x54FFF2 => {
                edi = 0x80000000;
                pc = 0x55002B;
                continue;
            }
            0x54FFF9 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x54FFFB;
                continue;
            }
            0x54FFFB => {
                if (fl_a as i32) <= 0 { pc = 0x55002B; continue; }
                pc = 0x54FFFD;
                continue;
            }
            0x54FFFD => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x55002B; continue; }
                pc = 0x550001;
                continue;
            }
            0x550001 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x55002B; continue; }
                pc = 0x550005;
                continue;
            }
            0x550005 => {
                edi = 0x7FFFFFFF;
                pc = 0x55002B;
                continue;
            }
            0x55000C => {
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = eax;
                eax = self.m.r32(esi.wrapping_add(0x4C));
                let addo = self.m.r32(esi.wrapping_add(0x40));
                ebp = ebp.wrapping_add(self.m.r32(esi.wrapping_add(0x40)));
                fl_a = ebp; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = self.m.r32(esi.wrapping_add(0x44));
                edi = edi.wrapping_add(self.m.r32(esi.wrapping_add(0x44)));
                fl_a = edi; fl_b = addo;
                pc = 0x55002B;
                continue;
            }
            0x55002B => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x28));
                edx = edi;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x550042);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x550042); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FE20, 0x550042);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5500DA; continue; }
                pc = 0x55004A;
                continue;
            }
            0x55004A => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E7;
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                self.m.w32(esp.wrapping_add(0x10), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x550086; continue; }
                pc = 0x550064;
                continue;
            }
            0x550064 => {
                fl_a = ebx; fl_b = 0xFFDC;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x550098; continue; }
                pc = 0x55006C;
                continue;
            }
            0x55006C => {
                let addo = self.m.r32(esp.wrapping_add(0xC));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0xC)));
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0xFFDC;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54FF8C; continue; }
                pc = 0x55007C;
                continue;
            }
            0x55007C => {
                ebx = 0xFFDC;
                pc = 0x54FF8C;
                continue;
            }
            0x550086 => {
                let addo = 0x28F;
                ebx = ebx.wrapping_add(0x28F);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x54FF8C; continue; }
                pc = 0x550098;
                continue;
            }
            0x550098 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x55009A;
                continue;
            }
            0x55009A => {
                fl_a = self.m.r32(esi.wrapping_add(0x40)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5500A8; continue; }
                pc = 0x55009F;
                continue;
            }
            0x55009F => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = edi;
                if fl_a == fl_b { pc = 0x54FE5A; continue; }
                pc = 0x5500A8;
                continue;
            }
            0x5500A8 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x44), (edi));
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x40), (ebp));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x28));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5500C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5500C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x54FE20, 0x5500C4);
                fl_a = eax & eax; fl_b = 0;
                eax = 1;
                if fl_a == 0 { pc = 0x5500D3; continue; }
                pc = 0x5500CD;
                continue;
            }
            0x5500CD => {
                self.m.w32(esi.wrapping_add(0x4C), (ebx));
                self.m.w32(esi.wrapping_add(0x48), (ebx));
                pc = 0x5500D3;
                continue;
            }
            0x5500D3 => {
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
            0x5500DA => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                ebp = self.m.r32(esp.wrapping_add(0x14));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x48), (ebx));
                self.m.w32(esi.wrapping_add(0x4C), (ebx));
                self.m.w32(esi.wrapping_add(0x68), (1));
                pc = 0x55009A;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
