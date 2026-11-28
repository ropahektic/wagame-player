//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x561040 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_561040(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x561040, 0);
        let mut pc = 0x561040u32;
        loop {
            match pc {
            0x561040 => {
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                if fl_a != fl_b { pc = 0x56106B; continue; }
                pc = 0x561061;
                continue;
            }
            0x561061 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = ebp;
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                pc = 0x561077;
                continue;
            }
            0x56106B => {
                edx = 1;
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx) as u32)) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x561077;
                continue;
            }
            0x561077 => {
                fl_a = edx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x561088; continue; }
                pc = 0x56107B;
                continue;
            }
            0x56107B => {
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
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x561088 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (ebp));
                if fl_a <= fl_b { pc = 0x5611CA; continue; }
                pc = 0x561099;
                continue;
            }
            0x561099 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56109B;
                continue;
            }
            0x56109B => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(ebx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4B34)); fl_b = 0;
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x450)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x56119E; continue; }
                pc = 0x5610B6;
                continue;
            }
            0x5610B6 => {
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if (fl_a as u8 as i8) < 0 { pc = 0x56119E; continue; }
                pc = 0x5610BE;
                continue;
            }
            0x5610BE => {
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                edi = (((edx & 0xFF) as u8 as i8 as i32) as u32);
                if fl_a == fl_b { pc = 0x5610D6; continue; }
                pc = 0x5610C7;
                continue;
            }
            0x5610C7 => {
                eax = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5610D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5610D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561040, 0x5610D4);
                pc = 0x5610DE;
                continue;
            }
            0x5610D6 => {
                eax = (self.m.r8(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC)) as u32);
                pc = 0x5610DE;
                continue;
            }
            0x5610DE => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56119E; continue; }
                pc = 0x5610E6;
                continue;
            }
            0x5610E6 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = (((self.m.r8(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7DE3)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x56119E; continue; }
                pc = 0x5610F6;
                continue;
            }
            0x5610F6 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = eax.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56110C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x56110C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561040, 0x56110C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x561123; continue; }
                pc = 0x561110;
                continue;
            }
            0x561110 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561123);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x561123); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561040, 0x561123);
                pc = 0x561123;
                continue;
            }
            0x561123 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edi = ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4630);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6B7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56113B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x56113B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561040, 0x56113B);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56114A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x56114A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561040, 0x56114A);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E2B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x561181; continue; }
                pc = 0x561159;
                continue;
            }
            0x561159 => {
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0x21) & 0xFF);
                if fl_a != fl_b { pc = 0x561181; continue; }
                pc = 0x56115E;
                continue;
            }
            0x56115E => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x7E2C)) as u32)) & 0xFF);
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((6) & 0xFF);
                if fl_a == fl_b { pc = 0x561181; continue; }
                pc = 0x561169;
                continue;
            }
            0x561169 => {
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a != fl_b { pc = 0x56117A; continue; }
                pc = 0x56116E;
                continue;
            }
            0x56116E => {
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x6B;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x561181; continue; }
                pc = 0x56117A;
                continue;
            }
            0x56117A => {
                edx = 1;
                pc = 0x561183;
                continue;
            }
            0x561181 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x561183;
                continue;
            }
            0x561183 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x451)) as u32);
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                eax = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561199);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547fc0(&mut r) { self.gen_bt.push(0x561199); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561040, 0x561199);
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x56119E;
                continue;
            }
            0x56119E => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x51C;
                ebx = ebx.wrapping_add(0x51C);
                fl_a = ebx; fl_b = addo;
                let addo = 0xBB8;
                ebp = ebp.wrapping_add(0xBB8);
                fl_a = ebp; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56109B; continue; }
                pc = 0x5611CA;
                continue;
            }
            0x5611CA => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5611e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5611e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5611E0, 0);
        let mut pc = 0x5611E0u32;
        loop {
            match pc {
            0x5611E0 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                fl_a = esp; fl_b = 0x414;
                esp = esp.wrapping_sub(0x414);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5612CA; continue; }
                pc = 0x5611FB;
                continue;
            }
            0x5611FB => {
                edi = self.m.r32(esi.wrapping_add(0x24));
                eax = (((self.m.r8(edi.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56120B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546a30(&mut r) { self.gen_bt.push(0x56120B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5611E0, 0x56120B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5612CA; continue; }
                pc = 0x561213;
                continue;
            }
            0x561213 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edi.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a <= fl_b { pc = 0x5612CA; continue; }
                pc = 0x561222;
                continue;
            }
            0x561222 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                pc = 0x561228;
                continue;
            }
            0x561228 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(0x4B34)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56129D; continue; }
                pc = 0x561236;
                continue;
            }
            0x561236 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x450)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x56129D; continue; }
                pc = 0x561240;
                continue;
            }
            0x561240 => {
                esi = self.m.r32(esp.wrapping_add(0x428));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                eax = (((self.m.r8(eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x450)) as u32) as u8 as i8 as i32) as u32);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561260);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x561260); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5611E0, 0x561260);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5612A4; continue; }
                pc = 0x561264;
                continue;
            }
            0x561264 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (((self.m.r8(ecx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x450)) as u32) as u8 as i8 as i32) as u32);
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DE3)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5612A4; continue; }
                pc = 0x56127C;
                continue;
            }
            0x56127C => {
                ecx = esp.wrapping_add(0x18);
                eax = ebp.wrapping_add(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x430));
                { let v = 0x2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56129B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x56129B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5611E0, 0x56129B);
                pc = 0x5612A4;
                continue;
            }
            0x56129D => {
                esi = self.m.r32(esp.wrapping_add(0x428));
                pc = 0x5612A4;
                continue;
            }
            0x5612A4 => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(esi.wrapping_add(0x24));
                edx = (self.m.r8(edi.wrapping_add(0x44C)) as u32);
                let addo = 0x51C;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(0x51C)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 0xBB8;
                ebx = ebx.wrapping_add(0xBB8);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x561228; continue; }
                pc = 0x5612CA;
                continue;
            }
            0x5612CA => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x414;
                esp = esp.wrapping_add(0x414);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5612e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5612e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5612E0, 0);
        let mut pc = 0x5612E0u32;
        loop {
            match pc {
            0x5612E0 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0x7D3;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == fl_b { pc = 0x5612F3; continue; }
                pc = 0x5612ED;
                continue;
            }
            0x5612ED => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5612F3 => {
                fl_a = self.m.r32(esi.wrapping_add(0x150)); fl_b = 0;
                if fl_a == fl_b { pc = 0x561300; continue; }
                pc = 0x5612FC;
                continue;
            }
            0x5612FC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x561306;
                continue;
            }
            0x561300 => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                pc = 0x561306;
                continue;
            }
            0x561306 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(edi, (eax));
                eax = self.m.r32(esi.wrapping_add(0x144));
                self.m.w32(edi.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56131B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55cc40(&mut r) { self.gen_bt.push(0x56131B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5612E0, 0x56131B);
                self.m.w32(edi.wrapping_add(8), (eax));
                fl_a = self.m.r32(esi.wrapping_add(0x154)); fl_b = 0;
                if fl_a != fl_b { pc = 0x561334; continue; }
                pc = 0x561327;
                continue;
            }
            0x561327 => {
                fl_a = self.m.r32(esi.wrapping_add(0x158)); fl_b = 0;
                if fl_a != fl_b { pc = 0x561334; continue; }
                pc = 0x561330;
                continue;
            }
            0x561330 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x561339;
                continue;
            }
            0x561334 => {
                eax = 1;
                pc = 0x561339;
                continue;
            }
            0x561339 => {
                self.m.w32(edi.wrapping_add(0xC), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x12C));
                self.m.w32(edi.wrapping_add(0x1C), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x130));
                self.m.w32(edi.wrapping_add(0x20), (edx));
                eax = self.m.r32(esi.wrapping_add(0x184));
                self.m.w32(edi.wrapping_add(0x18), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x530));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x64));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561367);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x561367); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5612E0, 0x561367);
                self.m.w32(edi.wrapping_add(0x24), (eax));
                fl_a = self.m.r32(esi.wrapping_add(0x12C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56138D; continue; }
                pc = 0x561373;
                continue;
            }
            0x561373 => {
                self.m.w32(edi.wrapping_add(0x10), (0xFFFFFFFF));
                edx = self.m.r32(esi.wrapping_add(0x174));
                self.m.w32(edi.wrapping_add(0x14), (edx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56138D => {
                fl_a = self.m.r32(esi.wrapping_add(0x178)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5613B0; continue; }
                pc = 0x561396;
                continue;
            }
            0x561396 => {
                self.m.w32(edi.wrapping_add(0x10), (0));
                edx = self.m.r32(esi.wrapping_add(0x174));
                self.m.w32(edi.wrapping_add(0x14), (edx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5613B0 => {
                ecx = self.m.r32(esi.wrapping_add(0x18C));
                self.m.w32(edi.wrapping_add(0x10), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x174));
                self.m.w32(edi.wrapping_add(0x14), (edx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5613d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5613d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5613D0, 0);
        let mut pc = 0x5613D0u32;
        loop {
            match pc {
            0x5613D0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5613e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5613e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5613E0, 0);
        let mut pc = 0x5613E0u32;
        loop {
            match pc {
            0x5613E0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r8(eax.wrapping_add(0xD9CC)) as u32);
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x56140D; continue; }
                pc = 0x5613F9;
                continue;
            }
            0x5613F9 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561406);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561480(&mut r) { self.gen_bt.push(0x561406); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5613E0, 0x561406);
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
            0x56140D => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x1C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x561426; continue; }
                pc = 0x561414;
                continue;
            }
            0x561414 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9CD)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x561426; continue; }
                pc = 0x56141D;
                continue;
            }
            0x56141D => {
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
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x561426 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B1)) as u32)) & 0xFF); fl_b = ((4) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9B3)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w8(esp.wrapping_add(0x1C), ((edx & 0xFF)) as u8);
                if fl_a == fl_b { pc = 0x561450; continue; }
                pc = 0x561440;
                continue;
            }
            0x561440 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9CD)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x561450; continue; }
                pc = 0x561448;
                continue;
            }
            0x561448 => {
                self.m.w8(esp.wrapping_add(0x1C), (1) as u8);
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                pc = 0x561450;
                continue;
            }
            0x561450 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561460);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561480(&mut r) { self.gen_bt.push(0x561460); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5613E0, 0x561460);
                fl_a = esi; fl_b = 1;
                esi = esi.wrapping_sub(1);
                edi = edi | eax;
                fl_a = edi; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x1C), ((ebx & 0xFF)) as u8);
                if (fl_a as i32) > 0 { pc = 0x561450; continue; }
                pc = 0x56146D;
                continue;
            }
            0x56146D => {
                eax = edi;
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

    /// WA 0x561480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_561480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x561480, 0);
        let mut pc = 0x561480u32;
        loop {
            match pc {
            0x561480 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60F641; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x3BC;
                esp = esp.wrapping_sub(0x3BC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x3D4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x258; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (0x47));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5614B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5614B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5614B8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x238; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5614CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5614CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5614CB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = edi.wrapping_add(0x19);
                self.m.w32(esp.wrapping_add(0x3D8), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5614E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5614E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5614E8);
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = esp.wrapping_add(0x34);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5614FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5614FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5614FC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x3E0)); fl_b = edi;
                self.m.w32(esp.wrapping_add(0x30), (edi));
                if fl_a != fl_b { pc = 0x56151C; continue; }
                pc = 0x56150C;
                continue;
            }
            0x56150C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561512);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x561512); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561512);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x561AFF;
                continue;
            }
            0x56151C => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r16(edx.wrapping_add(0xD968)) as u32);
                fl_a = self.m.r32(ecx.wrapping_add(0x7300)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56150C; continue; }
                pc = 0x561531;
                continue;
            }
            0x561531 => {
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                let addo = 0x3F84;
                ecx = ecx.wrapping_add(0x3F84);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x190)); fl_b = edi;
                if fl_a == fl_b { pc = 0x56150C; continue; }
                pc = 0x56155F;
                continue;
            }
            0x56155F => {
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56156D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541cc0(&mut r) { self.gen_bt.push(0x56156D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x56156D);
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x56150C; continue; }
                pc = 0x561571;
                continue;
            }
            0x561571 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebx; fl_b = edi;
                if fl_a == fl_b { pc = 0x56150C; continue; }
                pc = 0x561579;
                continue;
            }
            0x561579 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56158E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f630(&mut r) { self.gen_bt.push(0x56158E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x56158E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56150C; continue; }
                pc = 0x561596;
                continue;
            }
            0x561596 => {
                eax = self.m.r32(ebp.wrapping_add(0xE0));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                edx = eax.wrapping_add(eax.wrapping_mul(4));
                fl_a = self.m.r32(ebp.wrapping_add(0xDC)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5617BA; continue; }
                pc = 0x5615AE;
                continue;
            }
            0x5615AE => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD93C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5617BA; continue; }
                pc = 0x5615C1;
                continue;
            }
            0x5615C1 => {
                edx = self.m.r32(ecx.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_add(0xE4));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_add(0xE4)));
                fl_a = edx; fl_b = 0x2328;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5617BA; continue; }
                pc = 0x5615D9;
                continue;
            }
            0x5615D9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5615DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x5615DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5615DE);
                fl_a = eax & 0x70000; fl_b = 0;
                if fl_a != 0 { pc = 0x5617BA; continue; }
                pc = 0x5615E9;
                continue;
            }
            0x5615E9 => {
                edi = 1;
                self.m.w32(esp.wrapping_add(0x14), (0x1D0));
                pc = 0x5615F6;
                continue;
            }
            0x5615F6 => {
                eax = self.m.r32(esp.wrapping_add(0x3DC));
                ebp = self.m.r32(eax.wrapping_add(0x2C));
                ecx = (self.m.r8(ebp.wrapping_add(0x7E3F)) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56160F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565960(&mut r) { self.gen_bt.push(0x56160F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x56160F);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5616E6; continue; }
                pc = 0x561617;
                continue;
            }
            0x561617 => {
                edx = self.m.r32(ebp.wrapping_add(0x510));
                eax = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x24));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a == 0 { pc = 0x5616E6; continue; }
                pc = 0x561631;
                continue;
            }
            0x561631 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ebx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = ebx; fl_b = 0x196;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5616D4; continue; }
                pc = 0x561646;
                continue;
            }
            0x561646 => {
                eax = self.m.r32(esp.wrapping_add(0x3E0));
                esi = ebp.wrapping_add(0x4628);
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56165A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x56165A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x56165A);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5616E6; continue; }
                pc = 0x561662;
                continue;
            }
            0x561662 => {
                ecx = self.m.r32(esp.wrapping_add(0x3E0));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                eax = eax.wrapping_mul(0x8E);
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)));
                ecx = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2C10));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1FD0));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edx = (edx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = eax; fl_b = edx;
                if fl_a > fl_b { pc = 0x5616E6; continue; }
                pc = 0x56169A;
                continue;
            }
            0x56169A => {
                fl_a = self.m.r32(ebp.wrapping_add(0x45D4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5616D4; continue; }
                pc = 0x5616A3;
                continue;
            }
            0x5616A3 => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9A5)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5616D4; continue; }
                pc = 0x5616AF;
                continue;
            }
            0x5616AF => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5616B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565a10(&mut r) { self.gen_bt.push(0x5616B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5616B7);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5616D4; continue; }
                pc = 0x5616BB;
                continue;
            }
            0x5616BB => {
                fl_a = ebx; fl_b = 0x1EA;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5616CD; continue; }
                pc = 0x5616C3;
                continue;
            }
            0x5616C3 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                pc = 0x5616D8;
                continue;
            }
            0x5616CD => {
                eax = 0x190;
                pc = 0x5616DC;
                continue;
            }
            0x5616D4 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x5616D8;
                continue;
            }
            0x5616D8 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5616E6; continue; }
                pc = 0x5616DC;
                continue;
            }
            0x5616DC => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5616E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x5616E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5616E6);
                pc = 0x5616E6;
                continue;
            }
            0x5616E6 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0x1D0;
                eax = eax.wrapping_add(0x1D0);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = 0x80B0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5615F6; continue; }
                pc = 0x561701;
                continue;
            }
            0x561701 => {
                esi = self.m.r32(esp.wrapping_add(0x3DC));
                ebp = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD9A0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x56176A; continue; }
                pc = 0x561717;
                continue;
            }
            0x561717 => {
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561723);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x561723); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561723);
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561731);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x561731); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561731);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x561749; continue; }
                pc = 0x561735;
                continue;
            }
            0x561735 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56173F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56173F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x56173F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x561AFF;
                continue;
            }
            0x561749 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebp = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ebp.wrapping_add(0x510));
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                eax = eax.wrapping_mul(0x1D0);
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x48), (eax));
                pc = 0x56179A;
                continue;
            }
            0x56176A => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x561735; continue; }
                pc = 0x561771;
                continue;
            }
            0x561771 => {
                edx = esp.wrapping_add(0x18C);
                esi = esp.wrapping_add(0x188);
                edi = esp.wrapping_add(0x1C);
                self.m.w32(esp.wrapping_add(0x184), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561793);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541ac0(&mut r) { self.gen_bt.push(0x561793); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561793);
                esi = self.m.r32(esp.wrapping_add(0x3DC));
                pc = 0x56179A;
                continue;
            }
            0x56179A => {
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0xE0)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0xE0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xE0)); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0x5CC));
                self.m.w32(esp.wrapping_add(0x44), (eax));
                self.m.w32(esi.wrapping_add(0xE4), (ecx));
                pc = 0x561A5E;
                continue;
            }
            0x5617BA => {
                eax = ebx;
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x56186B; continue; }
                pc = 0x5617C5;
                continue;
            }
            0x5617C5 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5617DC; continue; }
                pc = 0x5617CA;
                continue;
            }
            0x5617CA => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x56186B; continue; }
                pc = 0x5617D3;
                continue;
            }
            0x5617D3 => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                pc = 0x561A47;
                continue;
            }
            0x5617DC => {
                fl_a = self.m.r32(ebp.wrapping_add(0x154)); fl_b = edi;
                if fl_a != fl_b { pc = 0x56150C; continue; }
                pc = 0x5617E8;
                continue;
            }
            0x5617E8 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x158)); fl_b = edi;
                if fl_a != fl_b { pc = 0x56150C; continue; }
                pc = 0x5617F4;
                continue;
            }
            0x5617F4 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(0xD93B)) as u32);
                self.m.w32(esp.wrapping_add(0x44), (2));
                self.m.w32(esp.wrapping_add(0x16C), (ecx));
                pc = 0x561810;
                continue;
            }
            0x561810 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x3E4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x561838; continue; }
                pc = 0x56181A;
                continue;
            }
            0x56181A => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x6CE;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56182B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x56182B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x56182B);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561838);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x561838); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561838);
                pc = 0x561838;
                continue;
            }
            0x561838 => {
                edi = 0x4BC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561842);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x561842); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561842);
                fl_a = self.m.r32(esp.wrapping_add(0x38)); fl_b = 0xFF9C0000;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x561AB9; continue; }
                pc = 0x561854;
                continue;
            }
            0x561854 => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x3D4), (1) as u8);
                if fl_a == 0 { pc = 0x561AD7; continue; }
                pc = 0x561864;
                continue;
            }
            0x561864 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x561AC7;
                continue;
            }
            0x56186B => {
                edi = 1;
                self.m.w32(esp.wrapping_add(0x14), (0x1D0));
                pc = 0x561884;
                continue;
            }
            0x561880 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x561884;
                continue;
            }
            0x561884 => {
                ebp = self.m.r32(ebp.wrapping_add(0x2C));
                edx = (self.m.r8(ebp.wrapping_add(0x7E3F)) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561896);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565960(&mut r) { self.gen_bt.push(0x561896); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561896);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x561990; continue; }
                pc = 0x56189E;
                continue;
            }
            0x56189E => {
                fl_a = ebx; fl_b = 1;
                if fl_a != fl_b { pc = 0x5618B3; continue; }
                pc = 0x5618A3;
                continue;
            }
            0x5618A3 => {
                fl_a = edi; fl_b = 0x3E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5618C7; continue; }
                pc = 0x5618A8;
                continue;
            }
            0x5618A8 => {
                fl_a = edi; fl_b = 0x46;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x561990; continue; }
                pc = 0x5618B1;
                continue;
            }
            0x5618B1 => {
                pc = 0x5618C7;
                continue;
            }
            0x5618B3 => {
                fl_a = ebx; fl_b = 4;
                if fl_a != fl_b { pc = 0x5618C7; continue; }
                pc = 0x5618B8;
                continue;
            }
            0x5618B8 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5618BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5659d0(&mut r) { self.gen_bt.push(0x5618BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5618BF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x561990; continue; }
                pc = 0x5618C7;
                continue;
            }
            0x5618C7 => {
                ebx = self.m.r32(ebp.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ebx.wrapping_add(0xD956)) as u32)) & 0xFF);
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 0x19;
                eax = eax.wrapping_add(0x19);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = eax;
                if fl_a == fl_b { pc = 0x561990; continue; }
                pc = 0x5618DF;
                continue;
            }
            0x5618DF => {
                eax = self.m.r32(esp.wrapping_add(0x3E0));
                esi = ebp.wrapping_add(0x4628);
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5618F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x5618F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5618F3);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x561990; continue; }
                pc = 0x5618FB;
                continue;
            }
            0x5618FB => {
                edx = self.m.r32(ebx.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0x196;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56192B; continue; }
                pc = 0x561909;
                continue;
            }
            0x561909 => {
                ecx = self.m.r32(esp.wrapping_add(0x3E0));
                ecx = ecx.wrapping_mul(0x51C);
                eax = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2C10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56192B; continue; }
                pc = 0x561924;
                continue;
            }
            0x561924 => {
                ecx = 1;
                pc = 0x56192D;
                continue;
            }
            0x56192B => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56192D;
                continue;
            }
            0x56192D => {
                eax = self.m.r32(esp.wrapping_add(0x3E0));
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                eax = eax.wrapping_mul(0x8E);
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1FD0)); fl_b = ecx;
                if fl_a > fl_b { pc = 0x561990; continue; }
                pc = 0x56194F;
                continue;
            }
            0x56194F => {
                fl_a = self.m.r32(ebp.wrapping_add(0x45D4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x561974; continue; }
                pc = 0x561958;
                continue;
            }
            0x561958 => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0xD9A5)) as u32) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x561974; continue; }
                pc = 0x561961;
                continue;
            }
            0x561961 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561969);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565a10(&mut r) { self.gen_bt.push(0x561969); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561969);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x561974; continue; }
                pc = 0x56196D;
                continue;
            }
            0x56196D => {
                { let v = 0x190; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x561987;
                continue;
            }
            0x561974 => {
                ecx = self.m.r32(ebp.wrapping_add(0x510));
                edx = self.m.r32(esp.wrapping_add(0x14));
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x24));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x561990; continue; }
                pc = 0x561986;
                continue;
            }
            0x561986 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x561987;
                continue;
            }
            0x561987 => {
                eax = esp.wrapping_add(0x20);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561990);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541970(&mut r) { self.gen_bt.push(0x561990); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561990);
                pc = 0x561990;
                continue;
            }
            0x561990 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebp = self.m.r32(esp.wrapping_add(0x3DC));
                let addo = 0x1D0;
                eax = eax.wrapping_add(0x1D0);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = 0x80B0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x561880; continue; }
                pc = 0x5619B2;
                continue;
            }
            0x5619B2 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD9A0)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x561A02; continue; }
                pc = 0x5619C1;
                continue;
            }
            0x5619C1 => {
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5619CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x5619CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5619CB);
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5619D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x5619D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x5619D9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x561735; continue; }
                pc = 0x5619E1;
                continue;
            }
            0x5619E1 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x510));
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                eax = eax.wrapping_mul(0x1D0);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x48), (edx));
                pc = 0x561A3F;
                continue;
            }
            0x561A02 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x561A1D; continue; }
                pc = 0x561A09;
                continue;
            }
            0x561A09 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561A13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x561A13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561A13);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x561AFF;
                continue;
            }
            0x561A1D => {
                edx = esp.wrapping_add(0x18C);
                esi = esp.wrapping_add(0x188);
                edi = esp.wrapping_add(0x1C);
                self.m.w32(esp.wrapping_add(0x184), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561A3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541ac0(&mut r) { self.gen_bt.push(0x561A3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561A3F);
                pc = 0x561A3F;
                continue;
            }
            0x561A3F => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x44), (eax));
                pc = 0x561A47;
                continue;
            }
            0x561A47 => {
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x561810; continue; }
                pc = 0x561A50;
                continue;
            }
            0x561A50 => {
                let addo = 1;
                { let v = (self.m.r32(ebp.wrapping_add(0xDC)).wrapping_add(1)); self.m.w32(ebp.wrapping_add(0xDC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xDC)); fl_b = addo;
                esi = self.m.r32(esp.wrapping_add(0x3DC));
                pc = 0x561A5E;
                continue;
            }
            0x561A5E => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x3E4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x561A98; continue; }
                pc = 0x561A68;
                continue;
            }
            0x561A68 => {
                fl_a = eax; fl_b = 4;
                if fl_a != fl_b { pc = 0x561A7A; continue; }
                pc = 0x561A6D;
                continue;
            }
            0x561A6D => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x18));
                edi = 0x6CD;
                pc = 0x561A85;
                continue;
            }
            0x561A7A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x18));
                edi = 0x69B;
                pc = 0x561A85;
                continue;
            }
            0x561A85 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561A8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x561A8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561A8B);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0x17; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561A98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547f60(&mut r) { self.gen_bt.push(0x561A98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561A98);
                pc = 0x561A98;
                continue;
            }
            0x561A98 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x51; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561AAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x561AAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561AAD);
                ebp = self.m.r32(esp.wrapping_add(0x3DC));
                pc = 0x561838;
                continue;
            }
            0x561AB9 => {
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x3D4), (2) as u8);
                if fl_a == 0 { pc = 0x561AD7; continue; }
                pc = 0x561AC5;
                continue;
            }
            0x561AC5 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x561AC7;
                continue;
            }
            0x561AC7 => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561AD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502490(&mut r) { self.gen_bt.push(0x561AD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561AD7);
                pc = 0x561AD7;
                continue;
            }
            0x561AD7 => {
                edx = 0xC;
                esi = ebp;
                self.m.w32(ebp.wrapping_add(0x1F4), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561AED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x561AED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561AED);
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561AF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x561AF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561480, 0x561AF7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 1;
                pc = 0x561AFF;
                continue;
            }
            0x561AFF => {
                ecx = self.m.r32(esp.wrapping_add(0x3CC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3C8;
                esp = esp.wrapping_add(0x3C8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// Crate shower 0x561B20 (ESI = root): every 4000 (+0x1DC, 20 a frame) a weapon crate at a drop spot (0x53F630) while +0x1E0 counts down
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_561b20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x561B20, 0);
        let mut pc = 0x561B20u32;
        loop {
            match pc {
            0x561B20 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B63B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x3A4;
                esp = esp.wrapping_sub(0x3A4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561B49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x561B49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561B20, 0x561B49);
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                eax = esp.wrapping_add(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561B5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x561B5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561B20, 0x561B5D);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E4;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x561B9D; continue; }
                pc = 0x561B76;
                continue;
            }
            0x561B76 => {
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = ebx.wrapping_add(0xC);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x561B8C; continue; }
                pc = 0x561B86;
                continue;
            }
            0x561B86 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x561B8C;
                continue;
            }
            0x561B8C => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x561B9D; continue; }
                pc = 0x561B97;
                continue;
            }
            0x561B97 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x561B9D;
                continue;
            }
            0x561B9D => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(esi.wrapping_add(0x1DC)).wrapping_add(0xFFFFFFEC)); self.m.w32(esi.wrapping_add(0x1DC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1DC)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x1DC)); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x561CCF; continue; }
                pc = 0x561BB0;
                continue;
            }
            0x561BB0 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x1DC), (0xFA0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561BD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f630(&mut r) { self.gen_bt.push(0x561BD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561B20, 0x561BD0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x561BF2; continue; }
                pc = 0x561BD4;
                continue;
            }
            0x561BD4 => {
                self.m.w32(esi.wrapping_add(0x1E0), (ebx));
                ecx = self.m.r32(esp.wrapping_add(0x3B0));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3B0;
                esp = esp.wrapping_add(0x3B0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x561BF2 => {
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
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3C5C;
                ecx = ecx.wrapping_add(0x3C5C);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561C29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541cc0(&mut r) { self.gen_bt.push(0x561C29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561B20, 0x561C29);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x561BD4; continue; }
                pc = 0x561C2D;
                continue;
            }
            0x561C2D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9A0)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x10));
                if fl_a != fl_b { pc = 0x561C61; continue; }
                pc = 0x561C3F;
                continue;
            }
            0x561C3F => {
                ecx = self.m.r32(ecx.wrapping_add(0x510));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = eax.wrapping_mul(0x1D0);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                self.m.w32(esp.wrapping_add(0x28), (1));
                pc = 0x561C8D;
                continue;
            }
            0x561C61 => {
                fl_a = eax; fl_b = 0x3E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x561C72; continue; }
                pc = 0x561C66;
                continue;
            }
            0x561C66 => {
                fl_a = eax; fl_b = 0x46;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x561C72; continue; }
                pc = 0x561C6B;
                continue;
            }
            0x561C6B => {
                eax = 1;
                pc = 0x561C74;
                continue;
            }
            0x561C72 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x561C74;
                continue;
            }
            0x561C74 => {
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x168), (2));
                pc = 0x561C8D;
                continue;
            }
            0x561C8D => {
                { let v = 0x4DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561C97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x561C97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561B20, 0x561C97);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x4BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561CA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x561CA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561B20, 0x561CA8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x3B8), (ebx));
                if fl_a == fl_b { pc = 0x561CC8; continue; }
                pc = 0x561CBA;
                continue;
            }
            0x561CBA => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561CC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502490(&mut r) { self.gen_bt.push(0x561CC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561B20, 0x561CC8);
                pc = 0x561CC8;
                continue;
            }
            0x561CC8 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(0x1E0)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(0x1E0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1E0)); fl_b = addo;
                pc = 0x561CCF;
                continue;
            }
            0x561CCF => {
                ecx = self.m.r32(esp.wrapping_add(0x3B0));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3B0;
                esp = esp.wrapping_add(0x3B0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x561cf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_561cf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x561CF0, 0);
        let mut pc = 0x561CF0u32;
        loop {
            match pc {
            0x561CF0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B617; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x3FC;
                esp = esp.wrapping_sub(0x3FC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x414));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561D23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x561D23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561D23);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                eax = esp.wrapping_add(0x44);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561D58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x561D58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561D58);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x70);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561D6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x561D6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561D6B);
                eax = self.m.r32(ebp);
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 6;
                if fl_a > fl_b { pc = 0x56211B; continue; }
                pc = 0x561D7D;
                continue;
            }
            0x561D7D => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x562138));
                continue;
            }
            0x561D84 => {
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_sub(0x17);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561D92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547fc0(&mut r) { self.gen_bt.push(0x561D92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561D92);
                eax = 1;
                pc = 0x56211D;
                continue;
            }
            0x561D9C => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x4624), (5));
                eax = 1;
                pc = 0x56211D;
                continue;
            }
            0x561DB3 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD934)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x20), (0x30));
                self.m.w32(esp.wrapping_add(0x24), (ebx));
                self.m.w32(esp.wrapping_add(0x28), (0x3C));
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x561DE7; continue; }
                pc = 0x561DD7;
                continue;
            }
            0x561DD7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561DDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x561DDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561DDC);
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0xBB8;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x561DE3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                pc = 0x561DF0;
                continue;
            }
            0x561DE7 => {
                edx = (((eax & 0xFF) as u8 as i8 as i32) as u32);
                edx = edx.wrapping_mul(0x3E8);
                pc = 0x561DF0;
                continue;
            }
            0x561DF0 => {
                fl_a = self.m.r32(ebp); fl_b = 1;
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                self.m.w32(esp.wrapping_add(0x30), (ebx));
                self.m.w32(esp.wrapping_add(0x34), (0x64));
                self.m.w32(esp.wrapping_add(0x38), (0x32));
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                if fl_a != fl_b { pc = 0x561E76; continue; }
                pc = 0x561E12;
                continue;
            }
            0x561E12 => {
                eax = (((self.m.r16(ebp.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                ecx = (((self.m.r16(ebp.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                edi = 0x19C;
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (ebx));
                self.m.w32(esp.wrapping_add(0x48), (eax));
                self.m.w32(esp.wrapping_add(0x4C), (ecx));
                self.m.w32(esp.wrapping_add(0x50), (ebx));
                self.m.w32(esp.wrapping_add(0x54), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561E42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x561E42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561E42);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x414), (ebx));
                if fl_a == fl_b { pc = 0x561EB1; continue; }
                pc = 0x561E51;
                continue;
            }
            0x561E51 => {
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x48);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561E6C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_506660(&mut r) { self.gen_bt.push(0x561E6C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561E6C);
                eax = 1;
                pc = 0x56211D;
                continue;
            }
            0x561E76 => {
                edi = 0x114;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561E80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x561E80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561E80);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x414), (1));
                if fl_a == fl_b { pc = 0x561EB1; continue; }
                pc = 0x561E93;
                continue;
            }
            0x561E93 => {
                edx = self.m.r32(ebp.wrapping_add(8));
                ecx = (((self.m.r16(ebp.wrapping_add(6)) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (((self.m.r16(ebp.wrapping_add(4)) as u32) as u16 as i16 as i32) as u32);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561EB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504af0(&mut r) { self.gen_bt.push(0x561EB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561EB1);
                pc = 0x561EB1;
                continue;
            }
            0x561EB1 => {
                eax = 1;
                pc = 0x56211D;
                continue;
            }
            0x561EBB => {
                eax = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x561ED3; continue; }
                pc = 0x561EC4;
                continue;
            }
            0x561EC4 => {
                ecx = (((self.m.r16(ebp.wrapping_add(0xE)) as u32) as u16 as i16 as i32) as u32);
                eax = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                pc = 0x561EF8;
                continue;
            }
            0x561ED3 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561EE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f630(&mut r) { self.gen_bt.push(0x561EE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561EE8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56211B; continue; }
                pc = 0x561EF0;
                continue;
            }
            0x561EF0 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x561EF8;
                continue;
            }
            0x561EF8 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                esi = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x70), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x74), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x88), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x78), (esi));
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = 0x4BC;
                self.m.w32(esp.wrapping_add(0x6C), (ebx));
                self.m.w32(esp.wrapping_add(0x7C), (esi));
                self.m.w32(esp.wrapping_add(0x84), (edx));
                self.m.w32(esp.wrapping_add(0x80), (1));
                self.m.w32(esp.wrapping_add(0x1BC), (eax));
                self.m.w32(esp.wrapping_add(0x1B8), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561F4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x561F4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561F4F);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x414), (2));
                if fl_a == fl_b { pc = 0x561F7B; continue; }
                pc = 0x561F62;
                continue;
            }
            0x561F62 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x18)); fl_b = ebx;
                ecx = esp.wrapping_add(0x6C);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561F7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502490(&mut r) { self.gen_bt.push(0x561F7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561F7B);
                pc = 0x561F7B;
                continue;
            }
            0x561F7B => {
                eax = 1;
                pc = 0x56211D;
                continue;
            }
            0x561F85 => {
                eax = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x561F9D; continue; }
                pc = 0x561F8E;
                continue;
            }
            0x561F8E => {
                ecx = (((self.m.r16(ebp.wrapping_add(0xE)) as u32) as u16 as i16 as i32) as u32);
                eax = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                pc = 0x561FC2;
                continue;
            }
            0x561F9D => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x561FB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f630(&mut r) { self.gen_bt.push(0x561FB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x561FB2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56211B; continue; }
                pc = 0x561FBA;
                continue;
            }
            0x561FBA => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x561FC2;
                continue;
            }
            0x561FC2 => {
                edx = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x78), (edx));
                edx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x7C), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                self.m.w32(esp.wrapping_add(0x70), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x74), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                edi = 0x4BC;
                self.m.w32(esp.wrapping_add(0x6C), (ebx));
                self.m.w32(esp.wrapping_add(0x80), (2));
                self.m.w32(esp.wrapping_add(0x1A8), (eax));
                self.m.w32(esp.wrapping_add(0x1BC), (ecx));
                self.m.w32(esp.wrapping_add(0x1B8), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56200F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x56200F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x56200F);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x414), (3));
                if fl_a == fl_b { pc = 0x56203B; continue; }
                pc = 0x562022;
                continue;
            }
            0x562022 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x14)); fl_b = ebx;
                edx = esp.wrapping_add(0x6C);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56203B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502490(&mut r) { self.gen_bt.push(0x56203B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x56203B);
                pc = 0x56203B;
                continue;
            }
            0x56203B => {
                eax = 1;
                pc = 0x56211D;
                continue;
            }
            0x562045 => {
                eax = (self.m.r16(ebp.wrapping_add(0xC)) as u32);
                fl_a = (((eax & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if (fl_a as u16 as i16) < (fl_b as u16 as i16) { pc = 0x56205D; continue; }
                pc = 0x56204E;
                continue;
            }
            0x56204E => {
                ecx = (((self.m.r16(ebp.wrapping_add(0xE)) as u32) as u16 as i16 as i32) as u32);
                eax = (((eax & 0xFFFF) as u16 as i16 as i32) as u32);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                pc = 0x562082;
                continue;
            }
            0x56205D => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562072);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f630(&mut r) { self.gen_bt.push(0x562072); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x562072);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56211B; continue; }
                pc = 0x56207A;
                continue;
            }
            0x56207A => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x562082;
                continue;
            }
            0x562082 => {
                edx = self.m.r32(ebp.wrapping_add(4));
                self.m.w32(esp.wrapping_add(0x78), (edx));
                edx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x70), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x74), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                self.m.w32(esp.wrapping_add(0x7C), (edx));
                edx = self.m.r32(ebp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x1AC), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x1B0), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                edi = 0x4BC;
                self.m.w32(esp.wrapping_add(0x6C), (ebx));
                self.m.w32(esp.wrapping_add(0x80), (3));
                self.m.w32(esp.wrapping_add(0x1B4), (edx));
                self.m.w32(esp.wrapping_add(0x1BC), (eax));
                self.m.w32(esp.wrapping_add(0x1B8), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5620E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x5620E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x5620E3);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x414), (4));
                if fl_a == fl_b { pc = 0x562114; continue; }
                pc = 0x5620F6;
                continue;
            }
            0x5620F6 => {
                edx = self.m.r32(ebp.wrapping_add(0x1C));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xFFFFFFFE;
                fl_a = edx; fl_b = 0;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = esp.wrapping_add(0x70);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562114);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502490(&mut r) { self.gen_bt.push(0x562114); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x561CF0, 0x562114);
                pc = 0x562114;
                continue;
            }
            0x562114 => {
                eax = 1;
                pc = 0x56211D;
                continue;
            }
            0x56211B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56211D;
                continue;
            }
            0x56211D => {
                ecx = self.m.r32(esp.wrapping_add(0x40C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x408;
                esp = esp.wrapping_add(0x408);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x562160 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562160(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562160, 0);
        let mut pc = 0x562160u32;
        loop {
            match pc {
            0x562160 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561cf0(&mut r) { self.gen_bt.push(0x562171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562160, 0x562171);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x562194; continue; }
                pc = 0x562175;
                continue;
            }
            0x562175 => {
                eax = self.m.r32(edi);
                let addo = 0xFFFFFFF8;
                eax = eax.wrapping_add(0xFFFFFFF8);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 6;
                if fl_a > fl_b { pc = 0x56233E; continue; }
                pc = 0x562183;
                continue;
            }
            0x562183 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x562348));
                continue;
            }
            0x56218A => {
                self.m.w32(esi.wrapping_add(0x204), (1));
                pc = 0x562194;
                continue;
            }
            0x562194 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5621A1 => {
                self.m.w32(esi.wrapping_add(0x204), (0));
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5621B8 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(eax.wrapping_add(0x510));
                ecx = self.m.r32(edi.wrapping_add(0x63E8));
                edx = esp.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x59; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x63B0;
                edi = edi.wrapping_add(0x63B0);
                fl_a = edi; fl_b = addo;
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                self.m.w32(esp.wrapping_add(0x20), (8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5621F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x5621F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562160, 0x5621F1);
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                self.m.w32(esp.wrapping_add(0x1C), (8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562211);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x562211); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562160, 0x562211);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x562226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562160, 0x562226);
                ecx = self.m.r32(edi.wrapping_add(0x3C));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(8), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xA8;
                edx = esp.wrapping_add(8);
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0));
                { let v = 0x51; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 6;
                fl_a = ecx; fl_b = 0;
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x562263;
                continue;
            }
            0x562263 => {
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56226F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x56226F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562160, 0x56226F);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56227C => {
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (8));
                self.m.w32(esp.wrapping_add(0x14), (0));
                { let v = 0x5D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x562263;
                continue;
            }
            0x56229A => {
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                self.m.w32(esp.wrapping_add(0x1C), (0x64));
                self.m.w32(esp.wrapping_add(0x20), (0xA6));
                self.m.w32(esp.wrapping_add(0x24), (0x38));
                self.m.w32(esp.wrapping_add(0x28), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5622D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x5622D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562160, 0x5622D2);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x77D0));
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
                fl_c = (((edi as i32) >> (1 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (1 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                ecx = eax;
                fl_c = (((ecx as i32) >> (1 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (1 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5622FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x5622FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562160, 0x5622FD);
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56230A => {
                edx = esp.wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x562263;
                continue;
            }
            0x56231B => {
                self.m.w32(esi.wrapping_add(0x1FC), (0xFFFFFFFF));
                eax = self.m.r32(edi.wrapping_add(4));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                self.m.w32(esi.wrapping_add(0x1F8), (eax));
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56233E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x562370 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562370(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562370, 0);
        let mut pc = 0x562370u32;
        loop {
            match pc {
            0x562370 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r16(ecx.wrapping_add(0x4AB8)) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1FC)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5623D5; continue; }
                pc = 0x56238C;
                continue;
            }
            0x56238C => {
                pc = 0x562390;
                continue;
            }
            0x562390 => {
                fl_a = self.m.r32(eax.wrapping_add(0x4624)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5623D5; continue; }
                pc = 0x562398;
                continue;
            }
            0x562398 => {
                ecx = self.m.r32(esi.wrapping_add(0x1FC));
                ebx = self.m.r32(eax.wrapping_add(0x24));
                edx = ecx;
                edx = edx.wrapping_mul(0x88);
                edx = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4ABC));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x1F8));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5623DB; continue; }
                pc = 0x5623B8;
                continue;
            }
            0x5623B8 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1FC), (ecx));
                ecx = eax;
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r16(edx.wrapping_add(0x4AB8)) as u32);
                fl_a = self.m.r32(esi.wrapping_add(0x1FC)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x562390; continue; }
                pc = 0x5623D5;
                continue;
            }
            0x5623D5 => {
                eax = edi;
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
            0x5623DB => {
                edx = ecx;
                edx = edx.wrapping_mul(0x88);
                eax = ebx;
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4ABC));
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x1F8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5623D5; continue; }
                pc = 0x5623F6;
                continue;
            }
            0x5623F6 => {
                let addo = 0x4AC0;
                eax = eax.wrapping_add(0x4AC0);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562400);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562160(&mut r) { self.gen_bt.push(0x562400); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562370, 0x562400);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5623D5; continue; }
                pc = 0x562404;
                continue;
            }
            0x562404 => {
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x1FC)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x1FC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1FC)); fl_b = addo;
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

    /// WA 0x562420 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562420(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562420, 0);
        let mut pc = 0x562420u32;
        loop {
            match pc {
            0x562420 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562429);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_561cf0(&mut r) { self.gen_bt.push(0x562429); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562420, 0x562429);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x562449; continue; }
                pc = 0x56242D;
                continue;
            }
            0x56242D => {
                eax = self.m.r32(esi);
                let addo = 0xFFFFFFF1;
                eax = eax.wrapping_add(0xFFFFFFF1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x562480; continue; }
                pc = 0x562437;
                continue;
            }
            0x562437 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x562484));
                continue;
            }
            0x56243E => {
                eax = self.m.r32(edi.wrapping_add(0x1F8));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x562480; continue; }
                pc = 0x562449;
                continue;
            }
            0x562449 => {
                eax = 1;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x562450 => {
                self.m.w32(edi.wrapping_add(0x200), (0xFFFFFFFF));
                eax = 1;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x562461 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(ecx.wrapping_add(0x77DC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x562480; continue; }
                pc = 0x56246D;
                continue;
            }
            0x56246D => {
                eax = 1;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x562474 => {
                edx = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(edx.wrapping_add(0x77E0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x562449; continue; }
                pc = 0x562480;
                continue;
            }
            0x562480 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x5624a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5624a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5624A0, 0);
        let mut pc = 0x5624A0u32;
        loop {
            match pc {
            0x5624A0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r16(ecx.wrapping_add(0x4ABA)) as u32);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x200)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x562518; continue; }
                pc = 0x5624BC;
                continue;
            }
            0x5624BC => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x4624)); fl_b = 0;
                if fl_a != fl_b { pc = 0x562518; continue; }
                pc = 0x5624C8;
                continue;
            }
            0x5624C8 => {
                fl_a = self.m.r32(edi.wrapping_add(0x208)); fl_b = 0;
                if fl_a != fl_b { pc = 0x562518; continue; }
                pc = 0x5624D1;
                continue;
            }
            0x5624D1 => {
                fl_a = self.m.r32(edi.wrapping_add(0x204)); fl_b = 0;
                if fl_a != fl_b { pc = 0x562518; continue; }
                pc = 0x5624DA;
                continue;
            }
            0x5624DA => {
                ecx = self.m.r32(edi.wrapping_add(0x200));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = ecx.wrapping_mul(0x84);
                esi = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x8EBC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5624F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562420(&mut r) { self.gen_bt.push(0x5624F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5624A0, 0x5624F5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x562518; continue; }
                pc = 0x5624F9;
                continue;
            }
            0x5624F9 => {
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0x200)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0x200), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x200)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r16(ecx.wrapping_add(0x4ABA)) as u32);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(0x200)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5624BC; continue; }
                pc = 0x562518;
                continue;
            }
            0x562518 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x562520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562520, 0);
        let mut pc = 0x562520u32;
        loop {
            match pc {
            0x562520 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = ebp;
                eax = 1;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x18), (ebp));
                self.m.w32(edi.wrapping_add(0x1C), (ebp));
                self.m.w32(edi.wrapping_add(0x20), (eax));
                self.m.w32(edi.wrapping_add(4), (ebp));
                if fl_a == fl_b { pc = 0x562559; continue; }
                pc = 0x56253E;
                continue;
            }
            0x56253E => {
                self.m.w32(edi.wrapping_add(0x28), (ebp));
                eax = self.m.r32(ebx.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_add(8);
                self.m.w32(edi.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562550);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdc70(&mut r) { self.gen_bt.push(0x562550); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562520, 0x562550);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(4), (ebx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x562559 => {
                { let v = 0x420; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562566);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562566); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562520, 0x562566);
                { let v = 0x400; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562574);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562574); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562520, 0x562574);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x562593; continue; }
                pc = 0x56257B;
                continue;
            }
            0x56257B => {
                { let v = 0x400; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562587);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562587); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562520, 0x562587);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x24), (esi));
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
            0x562593 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x24), (esi));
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

    /// WA 0x5625a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5625a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5625A0, 0);
        let mut pc = 0x5625A0u32;
        loop {
            match pc {
            0x5625A0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60D29B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(edi, (0x669F8C));
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (0));
                self.m.w32(edi.wrapping_add(0x10), (0));
                self.m.w32(edi.wrapping_add(8), (0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5625DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5625DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5625A0, 0x5625DD);
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5625E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5625E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5625A0, 0x5625E9);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x14), (esi));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x10), (0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x2C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562608);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562520(&mut r) { self.gen_bt.push(0x562608); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5625A0, 0x562608);
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x562620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562620, 0);
        let mut pc = 0x562620u32;
        loop {
            match pc {
            0x562620 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562628);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562820(&mut r) { self.gen_bt.push(0x562628); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562620, 0x562628);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x562638; continue; }
                pc = 0x56262F;
                continue;
            }
            0x56262F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562635);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x562635); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562620, 0x562635);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x562638;
                continue;
            }
            0x562638 => {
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

    /// WA 0x562640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562640, 0);
        let mut pc = 0x562640u32;
        loop {
            match pc {
            0x562640 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60D29B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp, (0x669F8C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xC), (esi));
                self.m.w32(ebp.wrapping_add(0x10), (esi));
                self.m.w32(ebp.wrapping_add(8), (0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56267F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56267F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562640, 0x56267F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56268D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56268D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562640, 0x56268D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x14), (edi));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                eax = self.m.r32(ebx.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                self.m.w32(ebp.wrapping_add(0x2C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5626A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562520(&mut r) { self.gen_bt.push(0x5626A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562640, 0x5626A9);
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0xC));
                edx = self.m.r32(ebx);
                ecx = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1))) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                self.m.w32(ebp.wrapping_add(0x20), (ecx));
                eax = self.m.r32(ebx.wrapping_add(0xC));
                ecx = self.m.r32(ebx);
                edi = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                ecx = (self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = esi;
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                if fl_a == fl_b { pc = 0x5626EE; continue; }
                pc = 0x5626DC;
                continue;
            }
            0x5626DC => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(ebp.wrapping_add(0x1C), (edi));
                self.m.w32(ebp.wrapping_add(0x18), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5626EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5406a0(&mut r) { self.gen_bt.push(0x5626EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562640, 0x5626EE);
                pc = 0x5626EE;
                continue;
            }
            0x5626EE => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5626F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5628c0(&mut r) { self.gen_bt.push(0x5626F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562640, 0x5626F5);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x562710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562710, 0);
        let mut pc = 0x562710u32;
        loop {
            match pc {
            0x562710 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(eax.wrapping_add(0xC));
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x20)) as u32)) & 0xFF);
                esi = self.m.r32(eax);
                self.m.w8(edx.wrapping_add(esi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                esi = self.m.r32(eax);
                ebx = 1;
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w8(edx.wrapping_add(esi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                esi = self.m.r32(eax.wrapping_add(0xC));
                edx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(8), (esi));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = (self.m.r8(ecx.wrapping_add(0x20)) as u32);
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                esi = self.m.r32(eax.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(8), (esi));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = (self.m.r8(ecx.wrapping_add(0x1C)) as u32);
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                esi = self.m.r32(eax.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(8), (esi));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = (self.m.r8(ecx.wrapping_add(0x18)) as u32);
                self.m.w8(esi.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0xC)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0xC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(eax.wrapping_add(8), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562791);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5627a0(&mut r) { self.gen_bt.push(0x562791); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562710, 0x562791);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

    /// WA 0x5627a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5627a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5627A0, 0);
        let mut pc = 0x5627A0u32;
        loop {
            match pc {
            0x5627A0 => {
                eax = self.m.r32(edi.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5627B0;
                continue;
            }
            0x5627B0 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5627C3; continue; }
                pc = 0x5627B4;
                continue;
            }
            0x5627B4 => {
                ecx = self.m.r32(edi.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5627B0; continue; }
                pc = 0x5627C1;
                continue;
            }
            0x5627C1 => {
                pc = 0x5627C7;
                continue;
            }
            0x5627C3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5627EE; continue; }
                pc = 0x5627C7;
                continue;
            }
            0x5627C7 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5627CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5627CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5627A0, 0x5627CE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56280B; continue; }
                pc = 0x5627D2;
                continue;
            }
            0x5627D2 => {
                eax = self.m.r32(edi.wrapping_add(0x10));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5627D7;
                continue;
            }
            0x5627D7 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5627EA; continue; }
                pc = 0x5627DB;
                continue;
            }
            0x5627DB => {
                ecx = self.m.r32(edi.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5627D7; continue; }
                pc = 0x5627E8;
                continue;
            }
            0x5627E8 => {
                pc = 0x5627C7;
                continue;
            }
            0x5627EA => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5627C7; continue; }
                pc = 0x5627EE;
                continue;
            }
            0x5627EE => {
                edx = self.m.r32(ebx.wrapping_add(0xC));
                eax = self.m.r32(ebx);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), (0) as u8);
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0xC));
                self.m.w32(ebx.wrapping_add(8), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56280B => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x562820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562820, 0);
        let mut pc = 0x562820u32;
        loop {
            match pc {
            0x562820 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A67B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (ebx));
                self.m.w32(ebx, (0x669F8C));
                self.m.w32(esp.wrapping_add(0x14), (0));
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x562864; continue; }
                pc = 0x562853;
                continue;
            }
            0x562853 => {
                ecx = eax.wrapping_add(8);
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56285D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdce0(&mut r) { self.gen_bt.push(0x56285D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562820, 0x56285D);
                self.m.w32(ebx.wrapping_add(4), (0));
                pc = 0x562864;
                continue;
            }
            0x562864 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56286B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562e90(&mut r) { self.gen_bt.push(0x56286B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562820, 0x56286B);
                edi = self.m.r32(ebx.wrapping_add(0x1C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x562880; continue; }
                pc = 0x562872;
                continue;
            }
            0x562872 => {
                eax = self.m.r32(ebx.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56287F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540700(&mut r) { self.gen_bt.push(0x56287F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562820, 0x56287F);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x562880;
                continue;
            }
            0x562880 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x28)); fl_b = 0;
                if fl_a == fl_b { pc = 0x562896; continue; }
                pc = 0x562886;
                continue;
            }
            0x562886 => {
                eax = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x562896; continue; }
                pc = 0x56288D;
                continue;
            }
            0x56288D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562893);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x562893); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562820, 0x562893);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x562896;
                continue;
            }
            0x562896 => {
                ecx = self.m.r32(ebx.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56289F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56289F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562820, 0x56289F);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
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

    /// WA 0x5628c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5628c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5628C0, 0);
        let mut pc = 0x5628C0u32;
        loop {
            match pc {
            0x5628C0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60D278; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5628E1;
                continue;
            }
            0x5628E1 => {
                eax = self.m.r32(ebx.wrapping_add(0xC));
                ecx = self.m.r32(ebx);
                ecx = (self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 0x1F;
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                if fl_a > fl_b { pc = 0x562E01; continue; }
                pc = 0x5628F9;
                continue;
            }
            0x5628F9 => {
                edx = (self.m.r8(ecx.wrapping_add(0x562E64)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x562E18));
                continue;
            }
            0x562907 => {
                { let v = 0xB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562911);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562911); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562911);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562923);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562923); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562923);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0));
                if fl_a == 0 { pc = 0x562968; continue; }
                pc = 0x562936;
                continue;
            }
            0x562936 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56293F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5469c0(&mut r) { self.gen_bt.push(0x56293F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x56293F);
                self.m.w32(esi, (0x669DAC));
                eax = self.m.r32(ebx.wrapping_add(0xC));
                ecx = self.m.r32(ebx);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562961);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x562961); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562961);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x64;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0x64)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                pc = 0x562968;
                continue;
            }
            0x562968 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562975 => {
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56297F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56297F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x56297F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562991);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562991); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562991);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (1));
                if fl_a == 0 { pc = 0x5629AD; continue; }
                pc = 0x5629A4;
                continue;
            }
            0x5629A4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5629AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5069f0(&mut r) { self.gen_bt.push(0x5629AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x5629AD);
                pc = 0x5629AD;
                continue;
            }
            0x5629AD => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x5629BA => {
                { let v = 0x17C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5629C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5629C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x5629C4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x15C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5629D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5629D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x5629D6);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (2));
                if fl_a == 0 { pc = 0x5629F2; continue; }
                pc = 0x5629E9;
                continue;
            }
            0x5629E9 => {
                esi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5629F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501cb0(&mut r) { self.gen_bt.push(0x5629F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x5629F2);
                pc = 0x5629F2;
                continue;
            }
            0x5629F2 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x5629FF => {
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562A09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562A09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562A09);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562A1B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562A1B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562A1B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (3));
                if fl_a == 0 { pc = 0x562A37; continue; }
                pc = 0x562A2E;
                continue;
            }
            0x562A2E => {
                edi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562A37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f6d0(&mut r) { self.gen_bt.push(0x562A37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562A37);
                pc = 0x562A37;
                continue;
            }
            0x562A37 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562A44 => {
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562A4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562A4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562A4E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562A5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562A5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562A5D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (4));
                if fl_a == 0 { pc = 0x562A79; continue; }
                pc = 0x562A70;
                continue;
            }
            0x562A70 => {
                esi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562A79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554810(&mut r) { self.gen_bt.push(0x562A79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562A79);
                pc = 0x562A79;
                continue;
            }
            0x562A79 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562A86 => {
                { let v = 0x74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562A8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562A8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562A8D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562A9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562A9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562A9C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (5));
                if fl_a == 0 { pc = 0x562AB8; continue; }
                pc = 0x562AAF;
                continue;
            }
            0x562AAF => {
                esi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562AB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548370(&mut r) { self.gen_bt.push(0x562AB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562AB8);
                pc = 0x562AB8;
                continue;
            }
            0x562AB8 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562AC5 => {
                { let v = 0x177C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562ACF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562ACF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562ACF);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x175C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562AE1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562AE1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562AE1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (6));
                if fl_a == 0 { pc = 0x562AFD; continue; }
                pc = 0x562AF4;
                continue;
            }
            0x562AF4 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562AFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_505660(&mut r) { self.gen_bt.push(0x562AFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562AFD);
                pc = 0x562AFD;
                continue;
            }
            0x562AFD => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562B0A => {
                { let v = 0x460; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562B14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562B14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562B14);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x440; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562B26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562B26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562B26);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (7));
                if fl_a == 0 { pc = 0x562B42; continue; }
                pc = 0x562B39;
                continue;
            }
            0x562B39 => {
                esi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562B42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_555e40(&mut r) { self.gen_bt.push(0x562B42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562B42);
                pc = 0x562B42;
                continue;
            }
            0x562B42 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562B4F => {
                { let v = 0x41C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562B59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562B59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562B59);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3FC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562B6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562B6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562B6B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (8));
                if fl_a == 0 { pc = 0x562B87; continue; }
                pc = 0x562B7E;
                continue;
            }
            0x562B7E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562B87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50c800(&mut r) { self.gen_bt.push(0x562B87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562B87);
                pc = 0x562B87;
                continue;
            }
            0x562B87 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562B94 => {
                { let v = 0x13C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562B9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562B9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562B9E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x11C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562BB0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562BB0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562BB0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (9));
                if fl_a == 0 { pc = 0x562BF7; continue; }
                pc = 0x562BC3;
                continue;
            }
            0x562BC3 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562BCB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x562BCB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562BCB);
                self.m.w32(esi, (0x6642E8));
                eax = self.m.r32(ebx.wrapping_add(0xC));
                ecx = self.m.r32(ebx);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0xFC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562BF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x562BF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562BF0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x20;
                { let v = (self.m.r32(ebx.wrapping_add(0xC)).wrapping_add(0x20)); self.m.w32(ebx.wrapping_add(0xC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0xC)); fl_b = addo;
                pc = 0x562BF7;
                continue;
            }
            0x562BF7 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562C04 => {
                { let v = 0x4DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562C0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562C0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562C0E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x4BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562C20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562C20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562C20);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xA));
                if fl_a == 0 { pc = 0x562C3C; continue; }
                pc = 0x562C33;
                continue;
            }
            0x562C33 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562C3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_502a10(&mut r) { self.gen_bt.push(0x562C3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562C3C);
                pc = 0x562C3C;
                continue;
            }
            0x562C3C => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562C49 => {
                { let v = 0x40C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562C53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562C53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562C53);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3EC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562C65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562C65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562C65);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xB));
                if fl_a == 0 { pc = 0x562C81; continue; }
                pc = 0x562C78;
                continue;
            }
            0x562C78 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562C81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508350(&mut r) { self.gen_bt.push(0x562C81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562C81);
                pc = 0x562C81;
                continue;
            }
            0x562C81 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562C8E => {
                { let v = 0xA4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562C98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562C98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562C98);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x84; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562CAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562CAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562CAA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xC));
                if fl_a == 0 { pc = 0x562CC6; continue; }
                pc = 0x562CBD;
                continue;
            }
            0x562CBD => {
                esi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562CC6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_550920(&mut r) { self.gen_bt.push(0x562CC6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562CC6);
                pc = 0x562CC6;
                continue;
            }
            0x562CC6 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562CD3 => {
                { let v = 0x238; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562CDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562CDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562CDD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x218; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562CEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562CEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562CEF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xD));
                if fl_a == 0 { pc = 0x562D0B; continue; }
                pc = 0x562D02;
                continue;
            }
            0x562D02 => {
                esi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562D0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_555630(&mut r) { self.gen_bt.push(0x562D0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562D0B);
                pc = 0x562D0B;
                continue;
            }
            0x562D0B => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562D18 => {
                { let v = 0x34AC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562D22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562D22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562D22);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x348C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562D34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562D34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562D34);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xE));
                if fl_a == 0 { pc = 0x562D50; continue; }
                pc = 0x562D47;
                continue;
            }
            0x562D47 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562D50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548790(&mut r) { self.gen_bt.push(0x562D50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562D50);
                pc = 0x562D50;
                continue;
            }
            0x562D50 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562D5D => {
                { let v = 0x134; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562D67);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562D67); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562D67);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x114; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562D79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562D79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562D79);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0xF));
                if fl_a == 0 { pc = 0x562D95; continue; }
                pc = 0x562D8C;
                continue;
            }
            0x562D8C => {
                edi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562D95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_504cc0(&mut r) { self.gen_bt.push(0x562D95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562D95);
                pc = 0x562D95;
                continue;
            }
            0x562D95 => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562DA2 => {
                { let v = 0x168; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562DAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x562DAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562DAC);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x148; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562DBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x562DBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562DBE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (0x10));
                if fl_a == 0 { pc = 0x562DDA; continue; }
                pc = 0x562DD1;
                continue;
            }
            0x562DD1 => {
                esi = ebx;
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562DDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe500(&mut r) { self.gen_bt.push(0x562DDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5628C0, 0x562DDA);
                pc = 0x562DDA;
                continue;
            }
            0x562DDA => {
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                pc = 0x5628E1;
                continue;
            }
            0x562DE7 => {
                eax = 1;
                ecx = self.m.r32(esp.wrapping_add(0x10));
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
            0x562E01 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x562e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562E90, 0);
        let mut pc = 0x562E90u32;
        loop {
            match pc {
            0x562E90 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x10));
                let addo = 8;
                edi = edi.wrapping_add(8);
                fl_a = edi; fl_b = addo;
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x562EA0;
                continue;
            }
            0x562EA0 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x562EB3; continue; }
                pc = 0x562EA4;
                continue;
            }
            0x562EA4 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562EA0; continue; }
                pc = 0x562EB1;
                continue;
            }
            0x562EB1 => {
                pc = 0x562EB7;
                continue;
            }
            0x562EB3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562EE7; continue; }
                pc = 0x562EB7;
                continue;
            }
            0x562EB7 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562EC4; continue; }
                pc = 0x562EBB;
                continue;
            }
            0x562EBB => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562EC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x562EC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562E90, 0x562EC4);
                pc = 0x562EC4;
                continue;
            }
            0x562EC4 => {
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x562ED0;
                continue;
            }
            0x562ED0 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x562EE3; continue; }
                pc = 0x562ED4;
                continue;
            }
            0x562ED4 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562ED0; continue; }
                pc = 0x562EE1;
                continue;
            }
            0x562EE1 => {
                pc = 0x562EB7;
                continue;
            }
            0x562EE3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x562EBB; continue; }
                pc = 0x562EE7;
                continue;
            }
            0x562EE7 => {
                edx = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x563070;
                continue;
            }
            0x563070 => {
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5630A7; continue; }
                pc = 0x563076;
                continue;
            }
            0x563076 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56309C; continue; }
                pc = 0x563080;
                continue;
            }
            0x563080 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x563081;
                continue;
            }
            0x563081 => {
                eax = self.m.r32(edx.wrapping_add(0xC));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4))); fl_b = 0;
                if fl_a == fl_b { pc = 0x563093; continue; }
                pc = 0x56308A;
                continue;
            }
            0x56308A => {
                edi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(4)), (edi));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x563093;
                continue;
            }
            0x563093 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563081; continue; }
                pc = 0x56309B;
                continue;
            }
            0x56309B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56309C;
                continue;
            }
            0x56309C => {
                self.m.w32(edx.wrapping_add(8), (esi));
                self.m.w32(edx.wrapping_add(4), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5630A7;
                continue;
            }
            0x5630A7 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x562ef0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562ef0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562EF0, 0);
        let mut pc = 0x562EF0u32;
        loop {
            match pc {
            0x562EF0 => {
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562EFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x562EFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562EF0, 0x562EFA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x562F01; continue; }
                pc = 0x562EFE;
                continue;
            }
            0x562EFE => {
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x562F01 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562F1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x562F1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562EF0, 0x562F1E);
                eax = 1;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x562f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562F30, 0);
        let mut pc = 0x562F30u32;
        loop {
            match pc {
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
                self.m.ctx = (0x562F30, 0x562F74);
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

    /// WA 0x562fa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_562fa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x562FA0, 0);
        let mut pc = 0x562FA0u32;
        loop {
            match pc {
            0x562FA0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x10));
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x562FB0;
                continue;
            }
            0x562FB0 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x562FC3; continue; }
                pc = 0x562FB4;
                continue;
            }
            0x562FB4 => {
                ecx = self.m.r32(edi.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562FB0; continue; }
                pc = 0x562FC1;
                continue;
            }
            0x562FC1 => {
                pc = 0x562FC7;
                continue;
            }
            0x562FC3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562FF8; continue; }
                pc = 0x562FC7;
                continue;
            }
            0x562FC7 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x562FD0;
                continue;
            }
            0x562FD0 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x562FD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x562FD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x562FA0, 0x562FD8);
                eax = self.m.r32(edi.wrapping_add(0x10));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x562FE0;
                continue;
            }
            0x562FE0 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x562FF3; continue; }
                pc = 0x562FE4;
                continue;
            }
            0x562FE4 => {
                ecx = self.m.r32(edi.wrapping_add(0x14));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x562FE0; continue; }
                pc = 0x562FF1;
                continue;
            }
            0x562FF1 => {
                pc = 0x562FD0;
                continue;
            }
            0x562FF3 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x562FD0; continue; }
                pc = 0x562FF7;
                continue;
            }
            0x562FF7 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x562FF8;
                continue;
            }
            0x562FF8 => {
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

    /// WA 0x563000 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563000(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563000, 0);
        let mut pc = 0x563000u32;
        loop {
            match pc {
            0x563000 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(8);
                esi = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x563010;
                continue;
            }
            0x563010 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x563023; continue; }
                pc = 0x563014;
                continue;
            }
            0x563014 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x563010; continue; }
                pc = 0x563021;
                continue;
            }
            0x563021 => {
                pc = 0x563027;
                continue;
            }
            0x563023 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56304A; continue; }
                pc = 0x563027;
                continue;
            }
            0x563027 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56302E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56302E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563000, 0x56302E);
                eax = self.m.r32(edi.wrapping_add(8));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x563033;
                continue;
            }
            0x563033 => {
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x563046; continue; }
                pc = 0x563037;
                continue;
            }
            0x563037 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x563033; continue; }
                pc = 0x563044;
                continue;
            }
            0x563044 => {
                pc = 0x563027;
                continue;
            }
            0x563046 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x563027; continue; }
                pc = 0x56304A;
                continue;
            }
            0x56304A => {
                edx = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x563070;
                continue;
            }
            0x563070 => {
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5630A7; continue; }
                pc = 0x563076;
                continue;
            }
            0x563076 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56309C; continue; }
                pc = 0x563080;
                continue;
            }
            0x563080 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x563081;
                continue;
            }
            0x563081 => {
                eax = self.m.r32(edx.wrapping_add(0xC));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4))); fl_b = 0;
                if fl_a == fl_b { pc = 0x563093; continue; }
                pc = 0x56308A;
                continue;
            }
            0x56308A => {
                edi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(4)), (edi));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x563093;
                continue;
            }
            0x563093 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563081; continue; }
                pc = 0x56309B;
                continue;
            }
            0x56309B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56309C;
                continue;
            }
            0x56309C => {
                self.m.w32(edx.wrapping_add(8), (esi));
                self.m.w32(edx.wrapping_add(4), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5630A7;
                continue;
            }
            0x5630A7 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563070, 0);
        let mut pc = 0x563070u32;
        loop {
            match pc {
            0x563070 => {
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5630A7; continue; }
                pc = 0x563076;
                continue;
            }
            0x563076 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(8)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56309C; continue; }
                pc = 0x563080;
                continue;
            }
            0x563080 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x563081;
                continue;
            }
            0x563081 => {
                eax = self.m.r32(edx.wrapping_add(0xC));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4))); fl_b = 0;
                if fl_a == fl_b { pc = 0x563093; continue; }
                pc = 0x56308A;
                continue;
            }
            0x56308A => {
                edi = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(4)), (edi));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                pc = 0x563093;
                continue;
            }
            0x563093 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(8));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563081; continue; }
                pc = 0x56309B;
                continue;
            }
            0x56309B => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56309C;
                continue;
            }
            0x56309C => {
                self.m.w32(edx.wrapping_add(8), (esi));
                self.m.w32(edx.wrapping_add(4), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5630A7;
                continue;
            }
            0x5630A7 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5630b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5630b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5630B0, 0);
        let mut pc = 0x5630B0u32;
        loop {
            match pc {
            0x5630B0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A658; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x28));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                edx = eax;
                edx = edx.wrapping_mul(0xBB8);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(ebx, (0x669FA8));
                self.m.w32(ebx.wrapping_add(4), (eax));
                self.m.w32(ebx.wrapping_add(0xC), (ebp));
                esi = self.m.r32(ebp.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(esi.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                self.m.w32(ebx.wrapping_add(8), (edx));
                fl_a = self.m.r32(ebp.wrapping_add(0x7EF8)); fl_b = ecx;
                if fl_a == fl_b { pc = 0x5631E0; continue; }
                pc = 0x56310B;
                continue;
            }
            0x56310B => {
                ecx = self.m.r32(ebp.wrapping_add(4));
                edx = self.m.r32(ecx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edx.wrapping_add(0x24));
                edi = ebx.wrapping_add(0x20);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x14);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xF380)); fl_b = ebx;
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = (ebx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                eax = ebx;
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                eax = self.m.r32(eax.wrapping_mul(8).wrapping_add(0x6A9038));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56313F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56313F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5630B0, 0x56313F);
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563149);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x563149); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5630B0, 0x563149);
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563158);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x563158); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5630B0, 0x563158);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x20), (1) as u8);
                ebx = self.m.r32(esp.wrapping_add(0x28));
                if fl_a == 0 { pc = 0x56318B; continue; }
                pc = 0x56316C;
                continue;
            }
            0x56316C => {
                eax = self.m.r32(ebp.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xF380)); fl_b = ecx;
                ecx = (ecx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(4));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563189);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x563189); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5630B0, 0x563189);
                pc = 0x56318D;
                continue;
            }
            0x56318B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56318D;
                continue;
            }
            0x56318D => {
                self.m.w8(esp.wrapping_add(0x20), (0) as u8);
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56319C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56319C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5630B0, 0x56319C);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5631A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5631A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5630B0, 0x5631A8);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x20), (2) as u8);
                if fl_a == 0 { pc = 0x5631D4; continue; }
                pc = 0x5631B8;
                continue;
            }
            0x5631B8 => {
                edi = self.m.r32(edi);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5631CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x5631CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5630B0, 0x5631CC);
                self.m.w32(esi, (0x664144));
                pc = 0x5631D6;
                continue;
            }
            0x5631D4 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5631D6;
                continue;
            }
            0x5631D6 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x14), (esi));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5631E0;
                continue;
            }
            0x5631E0 => {
                self.m.w32(ebx.wrapping_add(0x1C), (ecx));
                self.m.w32(ebx.wrapping_add(0x18), (ecx));
                ecx = 0x10000;
                self.m.w32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x45F0), (ecx));
                self.m.w32(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x4608), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563210 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563210(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563210, 0);
        let mut pc = 0x563210u32;
        loop {
            match pc {
            0x563210 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563218);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563230(&mut r) { self.gen_bt.push(0x563218); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563210, 0x563218);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x563228; continue; }
                pc = 0x56321F;
                continue;
            }
            0x56321F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563225);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x563225); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563210, 0x563225);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x563228;
                continue;
            }
            0x563228 => {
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

    /// WA 0x563230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563230, 0);
        let mut pc = 0x563230u32;
        loop {
            match pc {
            0x563230 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A1B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(esp.wrapping_add(4), (edi));
                self.m.w32(edi, (0x669FA8));
                self.m.w32(esp.wrapping_add(0x10), (0));
                eax = self.m.r32(edi.wrapping_add(0xC));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5632A9; continue; }
                pc = 0x563267;
                continue;
            }
            0x563267 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(0x10));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x563298; continue; }
                pc = 0x56326F;
                continue;
            }
            0x56326F => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56327F; continue; }
                pc = 0x563276;
                continue;
            }
            0x563276 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56327F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56327F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563230, 0x56327F);
                pc = 0x56327F;
                continue;
            }
            0x56327F => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56328F; continue; }
                pc = 0x563286;
                continue;
            }
            0x563286 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56328F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56328F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563230, 0x56328F);
                pc = 0x56328F;
                continue;
            }
            0x56328F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563295);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x563295); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563230, 0x563295);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x563298;
                continue;
            }
            0x563298 => {
                ecx = self.m.r32(edi.wrapping_add(0x14));
                fl_a = ecx & ecx; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5632A9; continue; }
                pc = 0x5632A0;
                continue;
            }
            0x5632A0 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5632A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5632A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563230, 0x5632A9);
                pc = 0x5632A9;
                continue;
            }
            0x5632A9 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(edi, (0x669C58));
                edi = self.m.r32(esp);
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

    /// WA 0x5632c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5632c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5632C0, 0);
        let mut pc = 0x5632C0u32;
        loop {
            match pc {
            0x5632C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ecx.wrapping_add(0xC));
                ecx = esi;
                ecx = ecx.wrapping_mul(0x51C);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = eax;
                ecx = ecx.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a != fl_b { pc = 0x563301; continue; }
                pc = 0x5632E2;
                continue;
            }
            0x5632E2 => {
                edx = self.m.r32(ecx.wrapping_sub(4));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x563301; continue; }
                pc = 0x5632E9;
                continue;
            }
            0x5632E9 => {
                let addo = 0xFFFFFB60;
                ecx = ecx.wrapping_add(0xFFFFFB60);
                fl_a = ecx; fl_b = addo;
                pc = 0x5632F0;
                continue;
            }
            0x5632F0 => {
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5632F0; continue; }
                pc = 0x5632FD;
                continue;
            }
            0x5632FD => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x563306; continue; }
                pc = 0x563301;
                continue;
            }
            0x563301 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x563306 => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                esi = esi.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x563321; continue; }
                pc = 0x563319;
                continue;
            }
            0x563319 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x563321 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x7E22)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x563334; continue; }
                pc = 0x56332A;
                continue;
            }
            0x56332A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax.wrapping_mul(8).wrapping_add(1);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x563334 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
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

    /// WA 0x563340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563340, 0);
        let mut pc = 0x563340u32;
        loop {
            match pc {
            0x563340 => {
                eax = self.m.r32(ecx.wrapping_add(0x20));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563350 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563350(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563350, 0);
        let mut pc = 0x563350u32;
        loop {
            match pc {
            0x563350 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ebp = self.m.r32(esi.wrapping_add(4));
                eax = ebp;
                eax = eax.wrapping_mul(0x51C);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4624));
                eax = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4628);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56338C; continue; }
                pc = 0x563377;
                continue;
            }
            0x563377 => {
                let addo = 0xFFFFFB60;
                eax = eax.wrapping_add(0xFFFFFB60);
                fl_a = eax; fl_b = addo;
                pc = 0x563380;
                continue;
            }
            0x563380 => {
                let addo = self.m.r32(eax);
                edx = edx.wrapping_add(self.m.r32(eax));
                fl_a = edx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x563380; continue; }
                pc = 0x56338C;
                continue;
            }
            0x56338C => {
                eax = ebp;
                eax = eax.wrapping_mul(0x51C);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4618)); fl_b = ecx;
                eax = eax.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x4628);
                if fl_a != fl_b { pc = 0x5633C0; continue; }
                pc = 0x5633A6;
                continue;
            }
            0x5633A6 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_sub(4));
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5633BF; continue; }
                pc = 0x5633AE;
                continue;
            }
            0x5633AE => {
                let addo = 0xFFFFFB58;
                eax = eax.wrapping_add(0xFFFFFB58);
                fl_a = eax; fl_b = addo;
                pc = 0x5633B3;
                continue;
            }
            0x5633B3 => {
                let addo = self.m.r32(eax);
                ecx = ecx.wrapping_add(self.m.r32(eax));
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5633B3; continue; }
                pc = 0x5633BF;
                continue;
            }
            0x5633BF => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5633C0;
                continue;
            }
            0x5633C0 => {
                fl_a = self.m.r32(edi.wrapping_add(0x5F8)); fl_b = 0;
                eax = ecx.wrapping_add(edx.wrapping_mul(1));
                if fl_a != fl_b { pc = 0x563405; continue; }
                pc = 0x5633CC;
                continue;
            }
            0x5633CC => {
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x36;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5633F9; continue; }
                pc = 0x5633D8;
                continue;
            }
            0x5633D8 => {
                { let v = 0x71B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5633EC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x5633EC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563350, 0x5633EC);
                edx = self.m.r32(esi.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edx.wrapping_add(0x7EF4), (eax));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5633F9 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x4608), (eax));
                pc = 0x563418;
                continue;
            }
            0x563405 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(ecx.wrapping_add(0x5F8)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56340B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(ecx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x4608), (eax));
                pc = 0x563418;
                continue;
            }
            0x563418 => {
                eax = self.m.r32(esi.wrapping_add(4));
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x4608));
                fl_a = ecx; fl_b = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x45F0));
                ecx = ecx.wrapping_sub(self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x45F0)));
                if fl_a == fl_b { pc = 0x563459; continue; }
                pc = 0x56342E;
                continue;
            }
            0x56342E => {
                eax = edx;
                edx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = edx;
                edi = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563448; continue; }
                pc = 0x563442;
                continue;
            }
            0x563442 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edi));
                pc = 0x563448;
                continue;
            }
            0x563448 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563459; continue; }
                pc = 0x563453;
                continue;
            }
            0x563453 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edi));
                pc = 0x563459;
                continue;
            }
            0x563459 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x28F;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563495; continue; }
                pc = 0x563467;
                continue;
            }
            0x563467 => {
                edx = self.m.r32(esi.wrapping_add(4));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFFFAE2;
                fl_a = eax; fl_b = 0;
                let addo = 0x28F;
                eax = eax.wrapping_add(0x28F);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x45F0)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x45F0), v); }
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x45F0)); fl_b = addo;
                eax = eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x45F0);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x563495 => {
                eax = self.m.r32(esi.wrapping_add(4));
                esi = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x4608));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x45F0), (ecx));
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

    /// WA 0x5634b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5634b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5634B0, 0);
        let mut pc = 0x5634B0u32;
        loop {
            match pc {
            0x5634B0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5634D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x5634D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x5634D1);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                ebx = ebx.wrapping_add(0xFFFFFFFF);
                fl_a = ebx; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5634E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x5634E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x5634E4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFF;
                ebp = ebp.wrapping_add(0xFFFFFFFF);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5634F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f67f0(&mut r) { self.gen_bt.push(0x5634F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x5634F6);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563506);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x563506); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x563506);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                edx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563515);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f68a0(&mut r) { self.gen_bt.push(0x563515); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x563515);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563523);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563523); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x563523);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563537);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563537); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x563537);
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esi);
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56354B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56354B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x56354B);
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x20));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFE;
                edi = edi.wrapping_add(0xFFFFFFFE);
                fl_a = edi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563569);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563569); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x563569);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563580);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x563580); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x563580);
                edi = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563592);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563592); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x563592);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xFFFFFFFD;
                eax = eax.wrapping_add(0xFFFFFFFD);
                fl_a = eax; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x14));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5635AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5635AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x5635AA);
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esi);
                let addo = 0xFFFFFFFD;
                eax = eax.wrapping_add(0xFFFFFFFD);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5635C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5635C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x5635C2);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esi);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5635D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5635D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x5635D6);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5635E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5635E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x5635E5);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5635F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5635F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x5635F3);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563601);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563601); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x563601);
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56360E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56360E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5634B0, 0x56360E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563620, 0);
        let mut pc = 0x563620u32;
        loop {
            match pc {
            0x563620 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x20));
                esi = self.m.r32(edi.wrapping_add(4));
                ecx = self.m.r32(edi.wrapping_add(0xC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = addo;
                eax = esi;
                eax = eax.wrapping_mul(0x51C);
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4620)); fl_b = 0;
                ebp = eax.wrapping_add(ecx.wrapping_mul(1));
                if fl_a == fl_b { pc = 0x563679; continue; }
                pc = 0x563653;
                continue;
            }
            0x563653 => {
                edx = self.m.r32(ecx.wrapping_add(0x77D4));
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
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x563679; continue; }
                pc = 0x56366E;
                continue;
            }
            0x56366E => {
                edx = 1;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                pc = 0x563685;
                continue;
            }
            0x563679 => {
                self.m.w32(esp.wrapping_add(0x10), (0));
                edx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x563685;
                continue;
            }
            0x563685 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                esi = esi.wrapping_mul(0xBB8);
                ebx = 0x100;
                fl_a = ebx; fl_b = self.m.r32(eax);
                ebx = ebx.wrapping_sub(self.m.r32(eax));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a != fl_b { pc = 0x563722; continue; }
                pc = 0x5636A7;
                continue;
            }
            0x5636A7 => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD99D)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if (fl_a as u8 as i8) >= (fl_b as u8 as i8) { pc = 0x563722; continue; }
                pc = 0x5636B0;
                continue;
            }
            0x5636B0 => {
                fl_a = edx & edx; fl_b = 0;
                edx = 6;
                if fl_a != 0 { pc = 0x5636BC; continue; }
                pc = 0x5636B9;
                continue;
            }
            0x5636B9 => {
                edx = self.m.r32(edi.wrapping_add(8));
                pc = 0x5636BC;
                continue;
            }
            0x5636BC => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x1C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x24);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0x7324));
                ecx = self.m.r32(ecx.wrapping_add(0x7328));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x10));
                eax = ebp.wrapping_add(0x4114);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5636EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x5636EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x5636EA);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(0x18);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x3C));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x44));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56371E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x56371E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x56371E);
                edx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x563722;
                continue;
            }
            0x563722 => {
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = self.m.r32(edi.wrapping_add(4));
                ebx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x45F0));
                ebx = ebx.wrapping_mul(0x64);
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(edi.wrapping_add(0x18));
                if fl_a != fl_b { pc = 0x563742; continue; }
                pc = 0x56373D;
                continue;
            }
            0x56373D => {
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(0x1C));
                if fl_a == fl_b { pc = 0x563780; continue; }
                pc = 0x563742;
                continue;
            }
            0x563742 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x56374E; continue; }
                pc = 0x563746;
                continue;
            }
            0x563746 => {
                ecx = self.m.r32(eax.wrapping_add(0x732C));
                pc = 0x563758;
                continue;
            }
            0x56374E => {
                edx = self.m.r32(edi.wrapping_add(8));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x730C));
                pc = 0x563758;
                continue;
            }
            0x563758 => {
                edx = self.m.r32(edi.wrapping_add(0x20));
                esi = self.m.r32(edi.wrapping_add(0x14));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x7328));
                eax = self.m.r32(eax.wrapping_add(0x7324));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563776);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5634b0(&mut r) { self.gen_bt.push(0x563776); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x563776);
                eax = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(edi.wrapping_add(0x18), (ebx));
                self.m.w32(edi.wrapping_add(0x1C), (eax));
                pc = 0x563780;
                continue;
            }
            0x563780 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(edi.wrapping_add(0xC));
                ecx = ecx.wrapping_mul(0xBB8);
                edx = self.m.r32(eax.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x308));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56385C; continue; }
                pc = 0x56379E;
                continue;
            }
            0x56379E => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = 1;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                edx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x538));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x56385C; continue; }
                pc = 0x5637B5;
                continue;
            }
            0x5637B5 => {
                ecx = self.m.r32(eax.wrapping_add(0x534));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(8));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5637C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5637C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x5637C3);
                ecx = eax;
                eax = self.m.r32(ecx.wrapping_add(0x14));
                esi = self.m.r32(edi.wrapping_add(0x14));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_sub(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5637F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x5637F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x5637F1);
                eax = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563809);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563809); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x563809);
                edx = self.m.r32(edi.wrapping_add(0xC));
                edx = self.m.r32(edx.wrapping_add(0x7328));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx.wrapping_sub(3);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563823);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563823); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x563823);
                eax = self.m.r32(edi.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x20));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563840);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563840); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x563840);
                edx = self.m.r32(edi.wrapping_add(0xC));
                edx = self.m.r32(edx.wrapping_add(0x7328));
                ecx = self.m.r32(edi.wrapping_add(0x14));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x20));
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56385C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56385C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x56385C);
                pc = 0x56385C;
                continue;
            }
            0x56385C => {
                ecx = self.m.r32(edi.wrapping_add(4));
                edx = self.m.r32(edi.wrapping_add(0xC));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x418)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x563872; continue; }
                pc = 0x56386D;
                continue;
            }
            0x56386D => {
                ebp = 0x14;
                pc = 0x563872;
                continue;
            }
            0x563872 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5638FA; continue; }
                pc = 0x56387C;
                continue;
            }
            0x56387C => {
                self.m.w32(esp.wrapping_add(0x10), (esi));
                pc = 0x563880;
                continue;
            }
            0x563880 => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5638FA; continue; }
                pc = 0x56388A;
                continue;
            }
            0x56388A => {
                fl_a = ebx; fl_b = 0x80;
                ecx = 0x80;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x563899; continue; }
                pc = 0x563897;
                continue;
            }
            0x563897 => {
                ecx = ebx;
                pc = 0x563899;
                continue;
            }
            0x563899 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esp.wrapping_add(0x40));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (edx));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                edx = ecx;
                ecx = self.m.r32(eax.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5638DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x5638DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x5638DF);
                let addo = 0x10000;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(0x10000)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                fl_a = ebx; fl_b = 0x80;
                ebx = ebx.wrapping_sub(0x80);
                let addo = 0x100;
                ebp = ebp.wrapping_add(0x100);
                fl_a = ebp; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x563880; continue; }
                pc = 0x5638FA;
                continue;
            }
            0x5638FA => {
                eax = self.m.r32(edi.wrapping_add(4));
                edi = self.m.r32(edi.wrapping_add(0xC));
                fl_a = self.m.r32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x418)); fl_b = 0;
                if fl_a == fl_b { pc = 0x563948; continue; }
                pc = 0x56390A;
                continue;
            }
            0x56390A => {
                edx = self.m.r32(edi.wrapping_add(0x24));
                ecx = eax;
                ecx = ecx.wrapping_mul(0xBB8);
                fl_a = (((self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x563948; continue; }
                pc = 0x56391F;
                continue;
            }
            0x56391F => {
                eax = self.m.r32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x418));
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x48));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563948);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542170(&mut r) { self.gen_bt.push(0x563948); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563620, 0x563948);
                pc = 0x563948;
                continue;
            }
            0x563948 => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                let addo = 1;
                { let v = (self.m.r32(eax).wrapping_add(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563960 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563960(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563960, 0);
        let mut pc = 0x563960u32;
        loop {
            match pc {
            0x563960 => {
                eax = self.m.r32(ecx.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(0x7E50), (0x10000));
                edx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(edx.wrapping_add(0x7E58), (eax));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563980 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563980(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563980, 0);
        let mut pc = 0x563980u32;
        loop {
            match pc {
            0x563980 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = eax.wrapping_mul(4);
                eax = self.m.r32(ecx.wrapping_add(0xC));
                self.m.w32(eax.wrapping_add(0x7E54), (edx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5639a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5639a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5639A0, 0);
        let mut pc = 0x5639A0u32;
        loop {
            match pc {
            0x5639A0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60ABA0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x20));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5639C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5457d0(&mut r) { self.gen_bt.push(0x5639C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5639A0, 0x5639C7);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esi, (0x669FE8));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563A40; continue; }
                pc = 0x5639D9;
                continue;
            }
            0x5639D9 => {
                ebx = esi.wrapping_add(0x30);
                pc = 0x5639E0;
                continue;
            }
            0x5639E0 => {
                { let v = 0x44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5639E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x5639E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5639A0, 0x5639E7);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                self.m.w32(eax.wrapping_add(0x18), (ecx));
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (eax));
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x18), (1) as u8);
                if fl_a == 0 { pc = 0x563A2B; continue; }
                pc = 0x563A13;
                continue;
            }
            0x563A13 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563A29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5630b0(&mut r) { self.gen_bt.push(0x563A29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5639A0, 0x563A29);
                pc = 0x563A2D;
                continue;
            }
            0x563A2B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x563A2D;
                continue;
            }
            0x563A2D => {
                self.m.w8(esp.wrapping_add(0x18), (0) as u8);
                self.m.w32(ebx, (eax));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5639E0; continue; }
                pc = 0x563A3E;
                continue;
            }
            0x563A3E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x563A40;
                continue;
            }
            0x563A40 => {
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x2C), (ebp));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x563A83; continue; }
                pc = 0x563A48;
                continue;
            }
            0x563A48 => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ebp; fl_b = eax;
                self.m.w32(esi.wrapping_add(0x10), (ecx));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(0x18), (eax));
                self.m.w32(esi.wrapping_add(0x1C), (ecx));
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(esi.wrapping_add(0x24), (eax));
                self.m.w32(esi.wrapping_add(0x28), (eax));
                self.m.w32(esi.wrapping_add(4), (ebp));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563A83; continue; }
                pc = 0x563A67;
                continue;
            }
            0x563A67 => {
                ecx = esi.wrapping_add(0x30);
                pc = 0x563A70;
                continue;
            }
            0x563A70 => {
                edi = self.m.r32(ecx);
                edx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (edi));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563A70; continue; }
                pc = 0x563A83;
                continue;
            }
            0x563A83 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x28), (1));
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x563ab0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563ab0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563AB0, 0);
        let mut pc = 0x563AB0u32;
        loop {
            match pc {
            0x563AB0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563AB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563ad0(&mut r) { self.gen_bt.push(0x563AB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563AB0, 0x563AB8);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x563AC8; continue; }
                pc = 0x563ABF;
                continue;
            }
            0x563ABF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563AC5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x563AC5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563AB0, 0x563AC5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x563AC8;
                continue;
            }
            0x563AC8 => {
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

    /// WA 0x563ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563AD0, 0);
        let mut pc = 0x563AD0u32;
        loop {
            match pc {
            0x563AD0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A198; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (esi));
                self.m.w32(esi, (0x669FE8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                fl_a = self.m.r32(esi.wrapping_add(0x2C)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563B21; continue; }
                pc = 0x563B03;
                continue;
            }
            0x563B03 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0x30);
                pc = 0x563B07;
                continue;
            }
            0x563B07 => {
                ecx = self.m.r32(ebx);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x563B15; continue; }
                pc = 0x563B0D;
                continue;
            }
            0x563B0D => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563B15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563B15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563AD0, 0x563B15);
                pc = 0x563B15;
                continue;
            }
            0x563B15 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x2C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563B07; continue; }
                pc = 0x563B20;
                continue;
            }
            0x563B20 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x563B21;
                continue;
            }
            0x563B21 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x669C90));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563B30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x563B30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563AD0, 0x563B30);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi, (0x669C58));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x563b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563B50, 0);
        let mut pc = 0x563B50u32;
        loop {
            match pc {
            0x563B50 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B5D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x38));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x34));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(esi, (0x66A04C));
                self.m.w32(esi.wrapping_add(4), (ecx));
                self.m.w32(esi.wrapping_add(8), (ebp));
                edx = self.m.r32(ebp.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563BBD; continue; }
                pc = 0x563B9A;
                continue;
            }
            0x563B9A => {
                let addo = 0x453;
                edx = edx.wrapping_add(0x453);
                fl_a = edx; fl_b = addo;
                pc = 0x563BA0;
                continue;
            }
            0x563BA0 => {
                edi = (((self.m.r8(edx) as u32) as u8 as i8 as i32) as u32);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                if fl_a != fl_b { pc = 0x563BB0; continue; }
                pc = 0x563BA9;
                continue;
            }
            0x563BA9 => {
                self.m.w32(esp.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x10), (eax));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                pc = 0x563BB0;
                continue;
            }
            0x563BB0 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0xBB8;
                edx = edx.wrapping_add(0xBB8);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563BA0; continue; }
                pc = 0x563BBD;
                continue;
            }
            0x563BBD => {
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563BC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x563BC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563B50, 0x563BC4);
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563BD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x563BD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563B50, 0x563BD0);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x3C), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x30), (1) as u8);
                if fl_a == 0 { pc = 0x563BEF; continue; }
                pc = 0x563BE0;
                continue;
            }
            0x563BE0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563BED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5639a0(&mut r) { self.gen_bt.push(0x563BED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563B50, 0x563BED);
                pc = 0x563BF1;
                continue;
            }
            0x563BEF => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x563BF1;
                continue;
            }
            0x563BF1 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563c10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563c10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563C10, 0);
        let mut pc = 0x563C10u32;
        loop {
            match pc {
            0x563C10 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563C18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563c30(&mut r) { self.gen_bt.push(0x563C18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563C10, 0x563C18);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x563C28; continue; }
                pc = 0x563C1F;
                continue;
            }
            0x563C1F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563C25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x563C25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563C10, 0x563C25);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x563C28;
                continue;
            }
            0x563C28 => {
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

    /// WA 0x563c30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563c30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563C30, 0);
        let mut pc = 0x563C30u32;
        loop {
            match pc {
            0x563C30 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A1B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x66A04C));
                self.m.w32(esp.wrapping_add(0x10), (0));
                ecx = self.m.r32(esi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x563C6A; continue; }
                pc = 0x563C62;
                continue;
            }
            0x563C62 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563C6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563C6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563C30, 0x563C6A);
                pc = 0x563C6A;
                continue;
            }
            0x563C6A => {
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi, (0x669C58));
                esi = self.m.r32(esp);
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

    /// WA 0x563c80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563c80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563C80, 0);
        let mut pc = 0x563C80u32;
        loop {
            match pc {
            0x563C80 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563c90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563c90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563C90, 0);
        let mut pc = 0x563C90u32;
        loop {
            match pc {
            0x563C90 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563C9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563C9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563C90, 0x563C9A);
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563ca0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563ca0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563CA0, 0);
        let mut pc = 0x563CA0u32;
        loop {
            match pc {
            0x563CA0 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563cb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563cb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563CB0, 0);
        let mut pc = 0x563CB0u32;
        loop {
            match pc {
            0x563CB0 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x10));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563cc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563cc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563CC0, 0);
        let mut pc = 0x563CC0u32;
        loop {
            match pc {
            0x563CC0 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                pc = eax;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563cd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563cd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563CD0, 0);
        let mut pc = 0x563CD0u32;
        loop {
            match pc {
            0x563CD0 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563ce0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563ce0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563CE0, 0);
        let mut pc = 0x563CE0u32;
        loop {
            match pc {
            0x563CE0 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563cf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563cf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563CF0, 0);
        let mut pc = 0x563CF0u32;
        loop {
            match pc {
            0x563CF0 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x20));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563d00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563d00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563D00, 0);
        let mut pc = 0x563D00u32;
        loop {
            match pc {
            0x563D00 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x24));
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563d10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563d10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563D10, 0);
        let mut pc = 0x563D10u32;
        loop {
            match pc {
            0x563D10 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x30));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563D1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563D1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563D10, 0x563D1D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x563D23; continue; }
                pc = 0x563D21;
                continue;
            }
            0x563D21 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x563D23 => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x34));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563D2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563D2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563D10, 0x563D2F);
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x38));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = eax;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// TeamManager::Constructor 0x563D40 (this, world): the turn-order HUD (world +0x530)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563d40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563D40, 0);
        let mut pc = 0x563D40u32;
        loop {
            match pc {
            0x563D40 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60D1E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563D66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5457d0(&mut r) { self.gen_bt.push(0x563D66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563D40, 0x563D66);
                eax = self.m.r32(esp.wrapping_add(0x40));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (ebp));
                self.m.w32(esi, (0x66A088));
                self.m.w32(esi.wrapping_add(0x48), (eax));
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563DD4; continue; }
                pc = 0x563D89;
                continue;
            }
            0x563D89 => {
                edx = eax.wrapping_add(0x453);
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x563D93;
                continue;
            }
            0x563D93 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563DBD; continue; }
                pc = 0x563D9B;
                continue;
            }
            0x563D9B => {
                pc = 0x563DA0;
                continue;
            }
            0x563DA0 => {
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x563DC7; continue; }
                pc = 0x563DA4;
                continue;
            }
            0x563DA4 => {
                ebx = (((self.m.r8(edx) as u32) as u8 as i8 as i32) as u32);
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x14));
                if fl_a != fl_b { pc = 0x563DB2; continue; }
                pc = 0x563DAD;
                continue;
            }
            0x563DAD => {
                ecx = 1;
                pc = 0x563DB2;
                continue;
            }
            0x563DB2 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563DA0; continue; }
                pc = 0x563DB9;
                continue;
            }
            0x563DB9 => {
                fl_a = ecx; fl_b = ebp;
                if fl_a != fl_b { pc = 0x563DC7; continue; }
                pc = 0x563DBD;
                continue;
            }
            0x563DBD => {
                eax = (((self.m.r8(edx) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esp.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x14), (eax));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x563DC7;
                continue;
            }
            0x563DC7 => {
                let addo = 0xBB8;
                edx = edx.wrapping_add(0xBB8);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x10), v); }
                if fl_a != fl_b { pc = 0x563D93; continue; }
                pc = 0x563DD4;
                continue;
            }
            0x563DD4 => {
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563E2B; continue; }
                pc = 0x563DD8;
                continue;
            }
            0x563DD8 => {
                ebx = esi.wrapping_add(0x30);
                pc = 0x563DE0;
                continue;
            }
            0x563DE0 => {
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563DE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x563DE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563D40, 0x563DE7);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esp.wrapping_add(0x34), (1) as u8);
                if fl_a == 0 { pc = 0x563E16; continue; }
                pc = 0x563E04;
                continue;
            }
            0x563E04 => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edx = self.m.r32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563E14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563b50(&mut r) { self.gen_bt.push(0x563E14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563D40, 0x563E14);
                pc = 0x563E18;
                continue;
            }
            0x563E16 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x563E18;
                continue;
            }
            0x563E18 => {
                self.m.w8(esp.wrapping_add(0x34), (0) as u8);
                self.m.w32(ebx, (eax));
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563DE0; continue; }
                pc = 0x563E29;
                continue;
            }
            0x563E29 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x563E2B;
                continue;
            }
            0x563E2B => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x2C), (edi));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x563E6A; continue; }
                pc = 0x563E33;
                continue;
            }
            0x563E33 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x10), (eax));
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                self.m.w32(esi.wrapping_add(0x14), (ebp));
                self.m.w32(esi.wrapping_add(0x18), (ebp));
                self.m.w32(esi.wrapping_add(0x20), (ebp));
                self.m.w32(esi.wrapping_add(0x24), (ebp));
                self.m.w32(esi.wrapping_add(0x28), (ebp));
                self.m.w32(esi.wrapping_add(4), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563E6A; continue; }
                pc = 0x563E54;
                continue;
            }
            0x563E54 => {
                ecx = esi.wrapping_add(0x30);
                pc = 0x563E57;
                continue;
            }
            0x563E57 => {
                edi = self.m.r32(ecx);
                edx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (edi));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563E57; continue; }
                pc = 0x563E6A;
                continue;
            }
            0x563E6A => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x28), (1));
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563E90, 0);
        let mut pc = 0x563E90u32;
        loop {
            match pc {
            0x563E90 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563E98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_563eb0(&mut r) { self.gen_bt.push(0x563E98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563E90, 0x563E98);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x563EA8; continue; }
                pc = 0x563E9F;
                continue;
            }
            0x563E9F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563EA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x563EA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563E90, 0x563EA5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x563EA8;
                continue;
            }
            0x563EA8 => {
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

    /// WA 0x563eb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563eb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563EB0, 0);
        let mut pc = 0x563EB0u32;
        loop {
            match pc {
            0x563EB0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A198; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (esi));
                self.m.w32(esi, (0x66A088));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (0));
                fl_a = self.m.r32(esi.wrapping_add(0x2C)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x563F01; continue; }
                pc = 0x563EE3;
                continue;
            }
            0x563EE3 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esi.wrapping_add(0x30);
                pc = 0x563EE7;
                continue;
            }
            0x563EE7 => {
                ecx = self.m.r32(ebx);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x563EF5; continue; }
                pc = 0x563EED;
                continue;
            }
            0x563EED => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563EF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563EF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563EB0, 0x563EF5);
                pc = 0x563EF5;
                continue;
            }
            0x563EF5 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(0x2C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x563EE7; continue; }
                pc = 0x563F00;
                continue;
            }
            0x563F00 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x563F01;
                continue;
            }
            0x563F01 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x669C90));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563F10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x563F10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563EB0, 0x563F10);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi, (0x669C58));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x563f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563F30, 0);
        let mut pc = 0x563F30u32;
        loop {
            match pc {
            0x5458F0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x545915; continue; }
                pc = 0x5458FE;
                continue;
            }
            0x5458FE => {
                pc = 0x545900;
                continue;
            }
            0x545900 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x54590D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x54590D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563F30, 0x54590D);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545900; continue; }
                pc = 0x545915;
                continue;
            }
            0x545915 => {
                eax = self.m.r32(esi.wrapping_add(0x10));
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54594E; continue; }
                pc = 0x54591C;
                continue;
            }
            0x54591C => {
                let addo = 0xF5C;
                { let v = (self.m.r32(esi.wrapping_add(0x14)).wrapping_add(0xF5C)); self.m.w32(esi.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x14)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x54594E; continue; }
                pc = 0x54592C;
                continue;
            }
            0x54592C => {
                ecx = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4));
                eax = ecx.wrapping_add(eax.wrapping_mul(4));
                ecx = self.m.r32(eax);
                self.m.w32(eax, (edx));
                eax = self.m.r32(esi.wrapping_add(0x10));
                edx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(4), (ecx));
                self.m.w32(esi.wrapping_add(0x10), (0xFFFFFFFF));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                pc = 0x54594E;
                continue;
            }
            0x54594E => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                if fl_a == fl_b { pc = 0x545A0E; continue; }
                pc = 0x545959;
                continue;
            }
            0x545959 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5459EB; continue; }
                pc = 0x545962;
                continue;
            }
            0x545962 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x545A0E; continue; }
                pc = 0x54596B;
                continue;
            }
            0x54596B => {
                let addo = 0x20C;
                { let v = (self.m.r32(esi.wrapping_add(0x24)).wrapping_add(0x20C)); self.m.w32(esi.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x24));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545A0E; continue; }
                pc = 0x545985;
                continue;
            }
            0x545985 => {
                fl_a = self.m.r32(esi.wrapping_add(0x28)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5459A4; continue; }
                pc = 0x54598A;
                continue;
            }
            0x54598A => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5459A4; continue; }
                pc = 0x545991;
                continue;
            }
            0x545991 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                ecx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)));
                edi = self.m.r32(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5459A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5459A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563F30, 0x5459A4);
                pc = 0x5459A4;
                continue;
            }
            0x5459A4 => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                eax = ecx.wrapping_mul(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x24), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x28F;
                self.m.w32(esi.wrapping_add(0x20), (0x10000));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5459D7; continue; }
                pc = 0x5459D1;
                continue;
            }
            0x5459D1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x28)); fl_b = 1;
                if fl_a != fl_b { pc = 0x545A0E; continue; }
                pc = 0x5459D7;
                continue;
            }
            0x5459D7 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esi.wrapping_add(0x1C));
                edx = self.m.r32(edx.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5459E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5459E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563F30, 0x5459E4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5459EB => {
                let addo = 0x20C;
                { let v = (self.m.r32(esi.wrapping_add(0x24)).wrapping_add(0x20C)); self.m.w32(esi.wrapping_add(0x24), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x24)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x24));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x20)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x20), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x545A0E; continue; }
                pc = 0x545A01;
                continue;
            }
            0x545A01 => {
                self.m.w32(esi.wrapping_add(0x18), (2));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                self.m.w32(esi.wrapping_add(0x24), (ebx));
                pc = 0x545A0E;
                continue;
            }
            0x545A0E => {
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
            0x563F30 => {
                pc = 0x5458F0;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563f40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563f40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563F40, 0);
        let mut pc = 0x563F40u32;
        loop {
            match pc {
            0x563F40 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x30));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563F4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563F4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563F40, 0x563F4A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x563F50; continue; }
                pc = 0x563F4E;
                continue;
            }
            0x563F4E => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x563F50 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x34));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563F5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563F5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563F40, 0x563F5B);
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x38));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = eax;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563f70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563f70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563F70, 0);
        let mut pc = 0x563F70u32;
        loop {
            match pc {
            0x563F70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x64));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563F7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563F7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563F70, 0x563F7A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x563F94; continue; }
                pc = 0x563F7E;
                continue;
            }
            0x563F7E => {
                ecx = self.m.r32(esi.wrapping_add(0x48));
                eax = eax.wrapping_mul(0xBB8);
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x765)) as u32) as u8 as i8 as i32) as u32);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x563F94 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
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

    /// WA 0x563fa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563fa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563FA0, 0);
        let mut pc = 0x563FA0u32;
        loop {
            match pc {
            0x563FA0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x5C));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x563FAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x563FAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563FA0, 0x563FAA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x563FB5; continue; }
                pc = 0x563FAE;
                continue;
            }
            0x563FAE => {
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x563FB5 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x4C));
                ecx = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = edx;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x563fc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_563fc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x563FC0, 0);
        let mut pc = 0x563FC0u32;
        loop {
            match pc {
            0x563FC0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edx;
                self.m.w32(ebx.wrapping_add(0x1C), (0x118));
                self.m.w32(ebx.wrapping_add(0x430), (ebp));
                self.m.w32(ebx.wrapping_add(0x434), (eax));
                self.m.w32(ebx.wrapping_add(0x43C), (ecx));
                self.m.w32(ebx.wrapping_add(0x42C), (1));
                self.m.w32(ebx.wrapping_add(0x428), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564015);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x564015); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563FC0, 0x564015);
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564020);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x564020); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563FC0, 0x564020);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                if fl_a == fl_b { pc = 0x564044; continue; }
                pc = 0x56402F;
                continue;
            }
            0x56402F => {
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56403C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x56403C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563FC0, 0x56403C);
                self.m.w32(esi, (0x664144));
                pc = 0x564046;
                continue;
            }
            0x564044 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x564046;
                continue;
            }
            0x564046 => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(esp.wrapping_add(0x28));
                self.m.w32(esp.wrapping_add(0x18), (0xFFFFFFFF));
                self.m.w32(ebx.wrapping_add(4), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x43C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebx, (esi));
                self.m.w32(ebx.wrapping_add(0x440), (eax));
                self.m.w32(ebx.wrapping_add(0x444), (edi));
                self.m.w32(ebx.wrapping_add(8), (edx));
                self.m.w32(ebx.wrapping_add(0x14), (ebp));
                self.m.w32(ebx.wrapping_add(0xC), (ebp));
                self.m.w32(ebx.wrapping_add(0x10), (ebp));
                self.m.w32(ebx.wrapping_add(0x20), (ebp));
                self.m.w32(ebx.wrapping_add(0x24), (ebp));
                self.m.w32(ebx.wrapping_add(0x18), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x564095);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x564095); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x563FC0, 0x564095);
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
