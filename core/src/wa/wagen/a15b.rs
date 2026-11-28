//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x56c060 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56c060(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56C060, 0);
        let mut pc = 0x56C060u32;
        loop {
            match pc {
            0x56C060 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ebx.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ebp.wrapping_add(0x4DDC), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x18));
                edx = esi.wrapping_sub(1);
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x4DE0), (ecx));
                if fl_a != 0 { pc = 0x56C2C7; continue; }
                pc = 0x56C08D;
                continue;
            }
            0x56C08D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x4DD4)); fl_b = edi;
                if fl_a == fl_b { pc = 0x56C09F; continue; }
                pc = 0x56C099;
                continue;
            }
            0x56C099 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C09F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56c2e0(&mut r) { self.gen_bt.push(0x56C09F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C09F);
                pc = 0x56C09F;
                continue;
            }
            0x56C09F => {
                { let v = 0x30; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C0A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56C0A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C0A6);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                if fl_a == fl_b { pc = 0x56C0C1; continue; }
                pc = 0x56C0BA;
                continue;
            }
            0x56C0BA => {
                self.m.w32(eax.wrapping_add(4), (edi));
                self.m.w32(eax, (edi));
                edi = eax;
                pc = 0x56C0C1;
                continue;
            }
            0x56C0C1 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(ebp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x4DD4), (edi));
                self.m.w32(edi.wrapping_add(8), (eax));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                ecx = self.m.r32(ebp.wrapping_add(0x4DDC));
                eax = 0x88888889;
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
                edx = eax;
                edx = edx & 0x80000007;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56C0FA; continue; }
                pc = 0x56C0F5;
                continue;
            }
            0x56C0F5 => {
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                edx = edx | 0xFFFFFFF8;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x56C0FA;
                continue;
            }
            0x56C0FA => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x40;
                self.m.w32(ebp.wrapping_add(0x4DE4), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56C10C; continue; }
                pc = 0x56C107;
                continue;
            }
            0x56C107 => {
                eax = 0x40;
                pc = 0x56C10C;
                continue;
            }
            0x56C10C => {
                esi = 0x400;
                fl_a = eax; fl_b = esi;
                self.m.w32(ebp.wrapping_add(0x4DE4), (eax));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56C123; continue; }
                pc = 0x56C11F;
                continue;
            }
            0x56C11F => {
                self.m.w32(esp.wrapping_add(0x24), (eax));
                pc = 0x56C123;
                continue;
            }
            0x56C123 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ebx = self.m.r32(ebp.wrapping_add(0x4DE0));
                self.m.w32(ebp.wrapping_add(0x4DE4), (eax));
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = eax;
                edx = edx & 0x80000007;
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56C152; continue; }
                pc = 0x56C14D;
                continue;
            }
            0x56C14D => {
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                edx = edx | 0xFFFFFFF8;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                pc = 0x56C152;
                continue;
            }
            0x56C152 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x3A;
                self.m.w32(ebp.wrapping_add(0x4DE8), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56C164; continue; }
                pc = 0x56C15F;
                continue;
            }
            0x56C15F => {
                eax = 0x3A;
                pc = 0x56C164;
                continue;
            }
            0x56C164 => {
                fl_a = eax; fl_b = esi;
                self.m.w32(ebp.wrapping_add(0x4DE8), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56C170; continue; }
                pc = 0x56C16E;
                continue;
            }
            0x56C16E => {
                esi = eax;
                pc = 0x56C170;
                continue;
            }
            0x56C170 => {
                eax = ecx.wrapping_sub(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x24)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56C174)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(ebp.wrapping_add(0x4DE8), (esi));
                ecx = eax.wrapping_add(1);
                eax = ebx.wrapping_sub(1);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56C185)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(ebp.wrapping_add(0x4DEC), (ecx));
                edx = 4;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x4DF0), (eax));
                eax = eax.wrapping_mul(ecx);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi, (eax));
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C1B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56C1B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C1B1);
                self.m.w32(edi.wrapping_add(4), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(edi); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C1D1; continue; }
                pc = 0x56C1BD;
                continue;
            }
            0x56C1BD => {
                pc = 0x56C1C0;
                continue;
            }
            0x56C1C0 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)), (0));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C1C0; continue; }
                pc = 0x56C1D1;
                continue;
            }
            0x56C1D1 => {
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x56C2B8; continue; }
                pc = 0x56C1DE;
                continue;
            }
            0x56C1DE => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C294; continue; }
                pc = 0x56C1E8;
                continue;
            }
            0x56C1E8 => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C1EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x56C1EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C1EF);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56C205; continue; }
                pc = 0x56C1F6;
                continue;
            }
            0x56C1F6 => {
                self.m.w32(eax, (0x643F64));
                self.m.w32(eax.wrapping_add(4), (0));
                pc = 0x56C207;
                continue;
            }
            0x56C205 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56C207;
                continue;
            }
            0x56C207 => {
                edx = self.m.r32(edi.wrapping_add(4));
                self.m.w32(edx.wrapping_add(esi.wrapping_mul(4)), (eax));
                edx = self.m.r32(edi.wrapping_add(4));
                ebx = self.m.r32(edx.wrapping_add(esi.wrapping_mul(4)));
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(0x4DE8));
                ecx = self.m.r32(ebp.wrapping_add(0x4DE4));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if fl_a != fl_b { pc = 0x56C23D; continue; }
                pc = 0x56C22D;
                continue;
            }
            0x56C22D => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C23A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C23A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C23A);
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x56C23D;
                continue;
            }
            0x56C23D => {
                ebx = self.m.r32(ebx.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C259);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C259); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C259);
                ecx = self.m.r32(edi.wrapping_add(4));
                ebx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56C275; continue; }
                pc = 0x56C265;
                continue;
            }
            0x56C265 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x58));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C272);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C272); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C272);
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x56C275;
                continue;
            }
            0x56C275 => {
                ebx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C289);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C289); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C289);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C1E8; continue; }
                pc = 0x56C294;
                continue;
            }
            0x56C294 => {
                eax = self.m.r32(ebp.wrapping_add(0x4DE0));
                ecx = self.m.r32(ebp.wrapping_add(0x4DDC));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(0x9C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C2B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C2B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C060, 0x56C2B8);
                pc = 0x56C2B8;
                continue;
            }
            0x56C2B8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56C2C7 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56c2e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56c2e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56C2E0, 0);
        let mut pc = 0x56C2E0u32;
        loop {
            match pc {
            0x56C2E0 => {
                eax = esi.wrapping_sub(1);
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                if fl_a != 0 { pc = 0x56C322; continue; }
                pc = 0x56C2EC;
                continue;
            }
            0x56C2EC => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x4DD4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x56C2FF; continue; }
                pc = 0x56C2F8;
                continue;
            }
            0x56C2F8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56C2FF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C304);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_569bc0(&mut r) { self.gen_bt.push(0x56C304); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C2E0, 0x56C304);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C30A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56C30A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C2E0, 0x56C30A);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x4DD4), (0));
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56C322 => {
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

    /// WA 0x56c330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56c330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56C330, 0);
        let mut pc = 0x56C330u32;
        loop {
            match pc {
            0x56C330 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                ecx = eax.wrapping_sub(1);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x56C598; continue; }
                pc = 0x56C345;
                continue;
            }
            0x56C345 => {
                eax = self.m.r32(ebx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x4DD4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(8), (eax));
                if fl_a == 0 { pc = 0x56C598; continue; }
                pc = 0x56C358;
                continue;
            }
            0x56C358 => {
                edx = self.m.r32(eax.wrapping_add(4));
                fl_a = self.m.r32(edx); fl_b = 0;
                if fl_a == fl_b { pc = 0x56C598; continue; }
                pc = 0x56C364;
                continue;
            }
            0x56C364 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx.wrapping_add(0x3990), (0));
                eax = ebx.wrapping_add(0x3592);
                edx = 0xFF;
                esi = 0x10101;
                pc = 0x56C381;
                continue;
            }
            0x56C381 => {
                ecx = (self.m.r8(eax.wrapping_sub(1)) as u32);
                edi = (self.m.r8(eax) as u32);
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                edi = (self.m.r8(eax.wrapping_add(1)) as u32);
                fl_c = ((ecx as u64) >> (32 - 8)) as u32 & 1;
                ecx = ecx.wrapping_shl(8 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x402), (ecx));
                if fl_a != 0 { pc = 0x56C3A4; continue; }
                pc = 0x56C39E;
                continue;
            }
            0x56C39E => {
                self.m.w32(eax.wrapping_add(0x402), (esi));
                pc = 0x56C3A4;
                continue;
            }
            0x56C3A4 => {
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x56C381; continue; }
                pc = 0x56C3AC;
                continue;
            }
            0x56C3AC => {
                eax = self.m.r32(esp.wrapping_add(0x3C));
                ecx = self.m.r32(ebx.wrapping_add(0x4DE4));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56C3B7)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = self.m.r32(ebx.wrapping_add(0x4DE8));
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x44));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56C3C6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x10), (edi));
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x40));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56C3D3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x48));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56C3E0)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C3F8; continue; }
                pc = 0x56C3EA;
                continue;
            }
            0x56C3EA => {
                edx = edi;
                edi = ecx;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = edx;
                self.m.w32(esp.wrapping_add(0x38), (edx));
                pc = 0x56C3F8;
                continue;
            }
            0x56C3F8 => {
                fl_a = ebp; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C406; continue; }
                pc = 0x56C3FC;
                continue;
            }
            0x56C3FC => {
                edx = ebp;
                ebp = eax;
                eax = edx;
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                pc = 0x56C406;
                continue;
            }
            0x56C406 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56C410; continue; }
                pc = 0x56C40A;
                continue;
            }
            0x56C40A => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                pc = 0x56C410;
                continue;
            }
            0x56C410 => {
                edx = self.m.r32(ebx.wrapping_add(0x4DEC));
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C421; continue; }
                pc = 0x56C41A;
                continue;
            }
            0x56C41A => {
                ecx = edx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                pc = 0x56C421;
                continue;
            }
            0x56C421 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x56C427; continue; }
                pc = 0x56C425;
                continue;
            }
            0x56C425 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56C427;
                continue;
            }
            0x56C427 => {
                edx = self.m.r32(ebx.wrapping_add(0x4DF0));
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C438; continue; }
                pc = 0x56C431;
                continue;
            }
            0x56C431 => {
                eax = edx.wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x3C), (eax));
                pc = 0x56C438;
                continue;
            }
            0x56C438 => {
                fl_a = ebp; fl_b = eax;
                edx = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(edx.wrapping_add(0xC));
                esi = self.m.r32(edx.wrapping_add(0x10));
                edx = self.m.r32(edx.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x48), (esi));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x44), (ebp));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56C58E; continue; }
                pc = 0x56C459;
                continue;
            }
            0x56C459 => {
                pc = 0x56C460;
                continue;
            }
            0x56C460 => {
                fl_a = edi; fl_b = ecx;
                esi = edi;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56C57F; continue; }
                pc = 0x56C46E;
                continue;
            }
            0x56C46E => {
                pc = 0x56C470;
                continue;
            }
            0x56C470 => {
                eax = self.m.r32(ebx.wrapping_add(0x4DEC));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = eax.wrapping_mul(ebp);
                edx = self.m.r32(ecx.wrapping_add(4));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)));
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (edi));
                if fl_a != fl_b { pc = 0x56C49F; continue; }
                pc = 0x56C48F;
                continue;
            }
            0x56C48F => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C49C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C49C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C330, 0x56C49C);
                self.m.w32(edi.wrapping_add(4), (eax));
                pc = 0x56C49F;
                continue;
            }
            0x56C49F => {
                ecx = self.m.r32(edi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C4B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C4B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C330, 0x56C4B7);
                edx = self.m.r32(ebx.wrapping_add(0x4DE8));
                ecx = self.m.r32(ebx.wrapping_add(0x4DE4));
                edi = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_mul(esi);
                eax = edx;
                eax = eax.wrapping_mul(ebp);
                ebp = self.m.r32(ebx.wrapping_add(0x4DE0));
                esi = eax;
                esi = esi.wrapping_mul(self.m.r32(esp.wrapping_add(0x48)));
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x20));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x20)));
                fl_a = esi; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x40), (edx));
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C4F2; continue; }
                pc = 0x56C4EC;
                continue;
            }
            0x56C4EC => {
                fl_a = ebp; fl_b = eax;
                ebp = ebp.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x40), (ebp));
                pc = 0x56C4F2;
                continue;
            }
            0x56C4F2 => {
                ebp = self.m.r32(ebx.wrapping_add(0x4DE4));
                eax = self.m.r32(ebx.wrapping_add(0x4DDC));
                edx = ecx.wrapping_add(ebp.wrapping_mul(1));
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C509; continue; }
                pc = 0x56C505;
                continue;
            }
            0x56C505 => {
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ebp = eax;
                pc = 0x56C509;
                continue;
            }
            0x56C509 => {
                eax = self.m.r32(esp.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56C52F; continue; }
                pc = 0x56C511;
                continue;
            }
            0x56C511 => {
                self.m.w32(esp.wrapping_add(0x40), (eax));
                pc = 0x56C515;
                continue;
            }
            0x56C515 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C51D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x56C51D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C330, 0x56C51D);
                let addo = self.m.r32(esp.wrapping_add(0x54));
                esi = esi.wrapping_add(self.m.r32(esp.wrapping_add(0x54)));
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = edi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x40)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x40)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x40), v); }
                if fl_a != fl_b { pc = 0x56C515; continue; }
                pc = 0x56C52F;
                continue;
            }
            0x56C52F => {
                esi = self.m.r32(esp.wrapping_add(0x28));
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(0x18));
                if fl_a != fl_b { pc = 0x56C54D; continue; }
                pc = 0x56C53D;
                continue;
            }
            0x56C53D => {
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x58));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C54A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C54A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C330, 0x56C54A);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x56C54D;
                continue;
            }
            0x56C54D => {
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C55C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C55C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C330, 0x56C55C);
                esi = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                ebp = self.m.r32(esp.wrapping_add(0x44));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C470; continue; }
                pc = 0x56C577;
                continue;
            }
            0x56C577 => {
                eax = self.m.r32(esp.wrapping_add(0x3C));
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x56C57F;
                continue;
            }
            0x56C57F => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x44), (ebp));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C460; continue; }
                pc = 0x56C58E;
                continue;
            }
            0x56C58E => {
                let addo = 1;
                { let v = (self.m.r32(0x6AF35C).wrapping_add(1)); self.m.w32(0x6AF35C, v); }
                fl_a = self.m.r32(0x6AF35C); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x56C598;
                continue;
            }
            0x56C598 => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56c5a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56c5a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56C5A0, 0);
        let mut pc = 0x56C5A0u32;
        loop {
            match pc {
            0x56C5A0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = ebx & ebx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if (fl_a as i32) <= 0 { pc = 0x56C6DA; continue; }
                pc = 0x56C5B9;
                continue;
            }
            0x56C5B9 => {
                ecx = self.m.r32(esi.wrapping_add(0x4DE0));
                fl_a = ebx; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C5C8; continue; }
                pc = 0x56C5C3;
                continue;
            }
            0x56C5C3 => {
                self.m.w32(ebp.wrapping_add(0x10), (ecx));
                ebx = ecx;
                pc = 0x56C5C8;
                continue;
            }
            0x56C5C8 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                edx = eax;
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                edx = eax.wrapping_sub(1);
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x56C6DA; continue; }
                pc = 0x56C5E7;
                continue;
            }
            0x56C5E7 => {
                eax = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x4DD4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if fl_a == 0 { pc = 0x56C6DA; continue; }
                pc = 0x56C5FA;
                continue;
            }
            0x56C5FA => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (0));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) <= 0 { pc = 0x56C6DA; continue; }
                pc = 0x56C610;
                continue;
            }
            0x56C610 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56C6DA; continue; }
                pc = 0x56C618;
                continue;
            }
            0x56C618 => {
                ecx = self.m.r32(esi.wrapping_add(0x4DE8));
                eax = ebx;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = ecx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C62E; continue; }
                pc = 0x56C62A;
                continue;
            }
            0x56C62A => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x56C62E;
                continue;
            }
            0x56C62E => {
                ecx = self.m.r32(esi.wrapping_add(0x4DDC));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56C6C4; continue; }
                pc = 0x56C63E;
                continue;
            }
            0x56C63E => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(esi.wrapping_add(0x4DE4));
                fl_c = (ebx >> (19 - 1)) & 1;
                ebx = (ebx >> (0x13 & 31));
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (edx));
                edx = self.m.r32(ebp.wrapping_add(8));
                ebx = !ebx;
                ebx = ebx & 2;
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (edx));
                pc = 0x56C664;
                continue;
            }
            0x56C664 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C66C; continue; }
                pc = 0x56C66A;
                continue;
            }
            0x56C66A => {
                eax = ecx;
                pc = 0x56C66C;
                continue;
            }
            0x56C66C => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(ecx.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                edx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi.wrapping_add(0x3564));
                let addo = self.m.r32(esp.wrapping_add(0x28));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = edx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0x3560));
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edx; fl_b = addo;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = ecx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edi;
                ecx = ecx.wrapping_add(edi);
                fl_a = ecx; fl_b = addo;
                edx = eax;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C6A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a700(&mut r) { self.gen_bt.push(0x56C6A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C5A0, 0x56C6A6);
                eax = self.m.r32(esi.wrapping_add(0x4DE4));
                ecx = self.m.r32(esi.wrapping_add(0x4DDC));
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = addo;
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C664; continue; }
                pc = 0x56C6BD;
                continue;
            }
            0x56C6BD => {
                ebx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x56C6C4;
                continue;
            }
            0x56C6C4 => {
                let addo = self.m.r32(esi.wrapping_add(0x4DE8));
                edx = edx.wrapping_add(self.m.r32(esi.wrapping_add(0x4DE8)));
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x4DE0));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C610; continue; }
                pc = 0x56C6DA;
                continue;
            }
            0x56C6DA => {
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

    /// WA 0x56c6f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56c6f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56C6F0, 0);
        let mut pc = 0x56C6F0u32;
        loop {
            match pc {
            0x56C6F0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 0x864;
                esp = esp.wrapping_sub(0x864);
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x24);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x48);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C710);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C710); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C710);
                ecx = self.m.r32(0x79D6D4);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x3C));
                edx = ebp.wrapping_sub(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x2C);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C728);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C728); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C728);
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebp.wrapping_sub(0x24));
                edx = self.m.r32(ebp.wrapping_sub(0x20));
                { let v = 0x64DA70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x18), (ecx));
                self.m.w32(ebp.wrapping_sub(0x10), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C742);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x56C742); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C742);
                ebx = eax;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x14), (ebx));
                if fl_a == 0 { pc = 0x56C7B8; continue; }
                pc = 0x56C74E;
                continue;
            }
            0x56C74E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C753);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8c80(&mut r) { self.gen_bt.push(0x56C753); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C753);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (esi));
                if fl_a != 0 { pc = 0x56C760; continue; }
                pc = 0x56C75C;
                continue;
            }
            0x56C75C => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56C78A;
                continue;
            }
            0x56C760 => {
                ecx = self.m.r32(esi.wrapping_add(0x19C));
                eax = self.m.r32(esi.wrapping_add(0x1A0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C777);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab100(&mut r) { self.gen_bt.push(0x56C777); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C777);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56C78A; continue; }
                pc = 0x56C77D;
                continue;
            }
            0x56C77D => {
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C787);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56C787); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C787);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x56C78A;
                continue;
            }
            0x56C78A => {
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0xC), (edi));
                if fl_a != 0 { pc = 0x56C7C3; continue; }
                pc = 0x56C791;
                continue;
            }
            0x56C791 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x40));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x28);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C7A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C7A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C7A5);
                ecx = ebp.wrapping_sub(4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C7AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a90c0(&mut r) { self.gen_bt.push(0x56C7AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C7AF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C7B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x56C7B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C7B5);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x56C7B8;
                continue;
            }
            0x56C7B8 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56C7C3 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56C7D0; continue; }
                pc = 0x56C7C7;
                continue;
            }
            0x56C7C7 => {
                self.m.w32(esi.wrapping_add(0x40), (0x5D687C));
                pc = 0x56C7D2;
                continue;
            }
            0x56C7D0 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56C7D2;
                continue;
            }
            0x56C7D2 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C7DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_6062cc(&mut r) { self.gen_bt.push(0x56C7DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C7DA);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56C819; continue; }
                pc = 0x56C7E1;
                continue;
            }
            0x56C7E1 => {
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x40));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x50);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C7F5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56C7F5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C7F5);
                ecx = ebp.wrapping_sub(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C802);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a90c0(&mut r) { self.gen_bt.push(0x56C802); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C802);
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C80B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x56C80B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C80B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56C819 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56C834; continue; }
                pc = 0x56C820;
                continue;
            }
            0x56C820 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                self.m.w32(eax.wrapping_add(0x58), (ecx));
                { let v = (self.m.r32(eax.wrapping_add(0x60)) | 2); self.m.w32(eax.wrapping_add(0x60), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x60)); fl_b = 0;
                self.m.w32(eax.wrapping_add(0xA8), (1));
                pc = 0x56C834;
                continue;
            }
            0x56C834 => {
                edx = self.m.r32(ebp.wrapping_sub(0x18));
                ebx = self.m.r32(ebp.wrapping_sub(0xC));
                edi = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C850);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8640(&mut r) { self.gen_bt.push(0x56C850); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C850);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                { let v = 0x8AC8C8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x560);
                eax = ebp.wrapping_sub(0x4C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C866);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a10e0(&mut r) { self.gen_bt.push(0x56C866); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C866);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = ebp.wrapping_sub(0x85F);
                pc = 0x56C870;
                continue;
            }
            0x56C870 => {
                ecx = (self.m.r8(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(0x560)) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(0x55F)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_sub(1), ((ecx & 0xFF)) as u8);
                ecx = (self.m.r8(ebp.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(0x55E)) as u32);
                self.m.w8(esi, ((edx & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(1), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C870; continue; }
                pc = 0x56C89C;
                continue;
            }
            0x56C89C => {
                esi = self.m.r32(ebp.wrapping_sub(4));
                edx = ebp.wrapping_sub(0x860);
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C8B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a86f0(&mut r) { self.gen_bt.push(0x56C8B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C8B4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56C931; continue; }
                pc = 0x56C8BD;
                continue;
            }
            0x56C8BD => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x160);
                { let v = 0xFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C8D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56C8D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C8D3);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                self.m.w8(ebp.wrapping_sub(0x160), (0) as u8);
                if fl_a == 0 { pc = 0x56C931; continue; }
                pc = 0x56C8E1;
                continue;
            }
            0x56C8E1 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x56C931; continue; }
                pc = 0x56C8E5;
                continue;
            }
            0x56C8E5 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C8F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8170(&mut r) { self.gen_bt.push(0x56C8F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C8F3);
                ecx = 0x100;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C8FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ab210(&mut r) { self.gen_bt.push(0x56C8FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C8FF);
                self.m.w32(ebx.wrapping_add(0x28), (eax));
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x160);
                self.m.w32(esi.wrapping_add(0x130), (eax));
                edx = self.m.r32(ebx.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C91D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x56C91D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C91D);
                { let v = (self.m.r32(ebx.wrapping_add(8)) | 0x10); self.m.w32(ebx.wrapping_add(8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = 0;
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                { let v = (self.m.r32(ebx.wrapping_add(0x38)) | 0x2000); self.m.w32(ebx.wrapping_add(0x38), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x38)); fl_b = 0;
                self.m.w16(ebx.wrapping_add(0x16), (0x100) as u16);
                pc = 0x56C931;
                continue;
            }
            0x56C931 => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = 4;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                ecx = (ecx & !0xFF) | (((fl_a != 0) as u32) & 0xFF);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx | eax;
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C94A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56C94A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C94A);
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                edi = eax;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56C974; continue; }
                pc = 0x56C958;
                continue;
            }
            0x56C958 => {
                pc = 0x56C960;
                continue;
            }
            0x56C960 => {
                edx = eax;
                edx = edx.wrapping_mul(self.m.r32(ebp.wrapping_sub(0x1C)));
                let addo = self.m.r32(ebp.wrapping_sub(8));
                edx = edx.wrapping_add(self.m.r32(ebp.wrapping_sub(8)));
                fl_a = edx; fl_b = addo;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_sub(4), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56C960; continue; }
                pc = 0x56C974;
                continue;
            }
            0x56C974 => {
                esi = self.m.r32(ebp.wrapping_sub(4));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56C9A6; continue; }
                pc = 0x56C97B;
                continue;
            }
            0x56C97B => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x56C9A6; continue; }
                pc = 0x56C97F;
                continue;
            }
            0x56C97F => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56C998; continue; }
                pc = 0x56C986;
                continue;
            }
            0x56C986 => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x56C998; continue; }
                pc = 0x56C98A;
                continue;
            }
            0x56C98A => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C995);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8170(&mut r) { self.gen_bt.push(0x56C995); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C995);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x56C998;
                continue;
            }
            0x56C998 => {
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x44), (edi));
                if fl_a == 0 { pc = 0x56C9A6; continue; }
                pc = 0x56C99F;
                continue;
            }
            0x56C99F => {
                { let v = (self.m.r32(ebx.wrapping_add(8)) | 0x8000); self.m.w32(ebx.wrapping_add(8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = 0;
                pc = 0x56C9A6;
                continue;
            }
            0x56C9A6 => {
                eax = ebp.wrapping_sub(0x58);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x60), (0x1F4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C9B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2902(&mut r) { self.gen_bt.push(0x56C9B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C9B6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                edx = ebp.wrapping_sub(0x44);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x60);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                self.m.w32(ebp.wrapping_sub(0x44), (0x73436177));
                self.m.w8(ebp.wrapping_sub(0x40), (0) as u8);
                self.m.w32(ebp.wrapping_sub(0x3C), (ecx));
                self.m.w32(ebp.wrapping_sub(0x38), (0x10));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56C9DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a88a0(&mut r) { self.gen_bt.push(0x56C9DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56C9DD);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56CA33; continue; }
                pc = 0x56C9E4;
                continue;
            }
            0x56C9E4 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x56C9F5; continue; }
                pc = 0x56C9E8;
                continue;
            }
            0x56C9E8 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x40)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56C9F5; continue; }
                pc = 0x56C9EE;
                continue;
            }
            0x56C9EE => {
                eax = self.m.r32(ebx.wrapping_add(0x3C));
                self.m.w8(eax.wrapping_add(0x10), (1) as u8);
                pc = 0x56C9F5;
                continue;
            }
            0x56C9F5 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56CA33; continue; }
                pc = 0x56C9F9;
                continue;
            }
            0x56C9F9 => {
                { let v = (self.m.r32(esi.wrapping_add(0x60)) | 0x18000); self.m.w32(esi.wrapping_add(0x60), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x60)); fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56CA33; continue; }
                pc = 0x56CA04;
                continue;
            }
            0x56CA04 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x56CA33; continue; }
                pc = 0x56CA08;
                continue;
            }
            0x56CA08 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CA10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8ab0(&mut r) { self.gen_bt.push(0x56CA10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56CA10);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(8)) & 0x8000; fl_b = 0;
                if fl_a == 0 { pc = 0x56CA28; continue; }
                pc = 0x56CA1C;
                continue;
            }
            0x56CA1C => {
                ecx = self.m.r32(ebx.wrapping_add(0x44));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CA25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8ec0(&mut r) { self.gen_bt.push(0x56CA25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56CA25);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56CA28;
                continue;
            }
            0x56CA28 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CA30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a8b90(&mut r) { self.gen_bt.push(0x56CA30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56CA30);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56CA33;
                continue;
            }
            0x56CA33 => {
                edx = ebp.wrapping_sub(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CA40);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a90c0(&mut r) { self.gen_bt.push(0x56CA40); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56CA40);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CA46);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56CA46); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56CA46);
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CA52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x56CA52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56CA52);
                ecx = self.m.r32(0x79D6D4);
                edx = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x40));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x30);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CA69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56CA69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56C6F0, 0x56CA69);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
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

    /// WA 0x56cc40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56cc40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56CC40, 0);
        let mut pc = 0x56CC40u32;
        loop {
            match pc {
            0x56CC40 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(esp.wrapping_add(8));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(ecx.wrapping_add(0x3560), (eax));
                self.m.w32(ecx.wrapping_add(0x3564), (edx));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56cc60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56cc60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56CC60, 0);
        let mut pc = 0x56CC60u32;
        loop {
            match pc {
            0x56CC60 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                self.m.w32(ecx.wrapping_add(0x3550), (eax));
                self.m.w32(ecx.wrapping_add(0x3554), (edx));
                self.m.w32(ecx.wrapping_add(0x3558), (esi));
                self.m.w32(ecx.wrapping_add(0x355C), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56CCA3; continue; }
                pc = 0x56CC9D;
                continue;
            }
            0x56CC9D => {
                self.m.w32(ecx.wrapping_add(0x3550), (ebx));
                pc = 0x56CCA3;
                continue;
            }
            0x56CCA3 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56CCAD; continue; }
                pc = 0x56CCA7;
                continue;
            }
            0x56CCA7 => {
                self.m.w32(ecx.wrapping_add(0x3554), (ebx));
                pc = 0x56CCAD;
                continue;
            }
            0x56CCAD => {
                eax = self.m.r32(ecx.wrapping_add(0x3548));
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56CCBD; continue; }
                pc = 0x56CCB7;
                continue;
            }
            0x56CCB7 => {
                self.m.w32(ecx.wrapping_add(0x3558), (eax));
                pc = 0x56CCBD;
                continue;
            }
            0x56CCBD => {
                eax = self.m.r32(ecx.wrapping_add(0x354C));
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56CCCD; continue; }
                pc = 0x56CCC7;
                continue;
            }
            0x56CCC7 => {
                self.m.w32(ecx.wrapping_add(0x355C), (eax));
                pc = 0x56CCCD;
                continue;
            }
            0x56CCCD => {
                edi = self.m.r32(ecx.wrapping_add(0x355C));
                esi = self.m.r32(ecx.wrapping_add(0x3558));
                edx = self.m.r32(ecx.wrapping_add(0x3554));
                eax = self.m.r32(ecx.wrapping_add(0x3D9C));
                ecx = self.m.r32(ecx.wrapping_add(0x3550));
                fl_a = ecx; fl_b = ebx;
                self.m.w32(eax.wrapping_add(0x1C), (ecx));
                self.m.w32(eax.wrapping_add(0x20), (edx));
                self.m.w32(eax.wrapping_add(0x24), (esi));
                self.m.w32(eax.wrapping_add(0x28), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56CCFE; continue; }
                pc = 0x56CCFB;
                continue;
            }
            0x56CCFB => {
                self.m.w32(eax.wrapping_add(0x1C), (ebx));
                pc = 0x56CCFE;
                continue;
            }
            0x56CCFE => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56CD05; continue; }
                pc = 0x56CD02;
                continue;
            }
            0x56CD02 => {
                self.m.w32(eax.wrapping_add(0x20), (ebx));
                pc = 0x56CD05;
                continue;
            }
            0x56CD05 => {
                ecx = self.m.r32(eax.wrapping_add(0x14));
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56CD0F; continue; }
                pc = 0x56CD0C;
                continue;
            }
            0x56CD0C => {
                self.m.w32(eax.wrapping_add(0x24), (ecx));
                pc = 0x56CD0F;
                continue;
            }
            0x56CD0F => {
                ecx = self.m.r32(eax.wrapping_add(0x18));
                fl_a = edi; fl_b = ecx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56CD1C; continue; }
                pc = 0x56CD19;
                continue;
            }
            0x56CD19 => {
                self.m.w32(eax.wrapping_add(0x28), (ecx));
                pc = 0x56CD1C;
                continue;
            }
            0x56CD1C => {
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56cd20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56cd20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56CD20, 0);
        let mut pc = 0x56CD20u32;
        loop {
            match pc {
            0x56CD20 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x404;
                esp = esp.wrapping_sub(0x404);
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x56CD98; continue; }
                pc = 0x56CD3B;
                continue;
            }
            0x56CD3B => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56CD62; continue; }
                pc = 0x56CD3F;
                continue;
            }
            0x56CD3F => {
                fl_a = edx; fl_b = 0xFF;
                if fl_a != fl_b { pc = 0x56CD62; continue; }
                pc = 0x56CD47;
                continue;
            }
            0x56CD47 => {
                eax = esp.wrapping_add(0xC);
                edi = ebx.wrapping_add(0x358D);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CD57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1110(&mut r) { self.gen_bt.push(0x56CD57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CD20, 0x56CD57);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56CD62 => {
                fl_a = eax; fl_b = edx;
                ecx = 0x100;
                esi = 0x8AC8C8;
                edi = esp.wrapping_add(0x10);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56CD8A; continue; }
                pc = 0x56CD76;
                continue;
            }
            0x56CD76 => {
                ecx = edx;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                edi = esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x10);
                esi = ebx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x358D);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                pc = 0x56CD8A;
                continue;
            }
            0x56CD8A => {
                ecx = esp.wrapping_add(0xC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CD98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5a1110(&mut r) { self.gen_bt.push(0x56CD98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CD20, 0x56CD98);
                pc = 0x56CD98;
                continue;
            }
            0x56CD98 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56cdb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56cdb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56CDB0, 0);
        let mut pc = 0x56CDB0u32;
        loop {
            match pc {
            0x56CDB0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x24DF8;
                ebx = ebx.wrapping_add(0x24DF8);
                fl_a = ebx; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(4));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a <= fl_b { pc = 0x56CDD0; continue; }
                pc = 0x56CDC8;
                continue;
            }
            0x56CDC8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CDCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CDCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CDCD);
                pc = 0x56CDD0;
                continue;
            }
            0x56CDD0 => {
                ebp = self.m.r32(ebx.wrapping_add(8));
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = ebp;
                if fl_a <= fl_b { pc = 0x56CDDD; continue; }
                pc = 0x56CDD8;
                continue;
            }
            0x56CDD8 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CDDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CDDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CDDD);
                pc = 0x56CDDD;
                continue;
            }
            0x56CDDD => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x56CDE5; continue; }
                pc = 0x56CDE1;
                continue;
            }
            0x56CDE1 => {
                fl_a = ebx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56CDEA; continue; }
                pc = 0x56CDE5;
                continue;
            }
            0x56CDE5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CDEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CDEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CDEA);
                pc = 0x56CDEA;
                continue;
            }
            0x56CDEA => {
                fl_a = edi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x56CE32; continue; }
                pc = 0x56CDEE;
                continue;
            }
            0x56CDEE => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x56CDF7; continue; }
                pc = 0x56CDF2;
                continue;
            }
            0x56CDF2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CDF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CDF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CDF7);
                pc = 0x56CDF7;
                continue;
            }
            0x56CDF7 => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x56CE01; continue; }
                pc = 0x56CDFC;
                continue;
            }
            0x56CDFC => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE01);
                pc = 0x56CE01;
                continue;
            }
            0x56CE01 => {
                ecx = self.m.r32(edi);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56CE0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE0A);
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56CE23; continue; }
                pc = 0x56CE0E;
                continue;
            }
            0x56CE0E => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x56CE18; continue; }
                pc = 0x56CE13;
                continue;
            }
            0x56CE13 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE18);
                pc = 0x56CE18;
                continue;
            }
            0x56CE18 => {
                ecx = self.m.r32(edi);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56CE21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE21);
                esi = eax;
                pc = 0x56CE23;
                continue;
            }
            0x56CE23 => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x56CE2D; continue; }
                pc = 0x56CE28;
                continue;
            }
            0x56CE28 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE2D);
                pc = 0x56CE2D;
                continue;
            }
            0x56CE2D => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                pc = 0x56CDD0;
                continue;
            }
            0x56CE32 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56CEB9; continue; }
                pc = 0x56CE3A;
                continue;
            }
            0x56CE3A => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a370(&mut r) { self.gen_bt.push(0x56CE43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE43);
                edi = self.m.r32(ebx.wrapping_add(4));
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a <= fl_b { pc = 0x56CE50; continue; }
                pc = 0x56CE4B;
                continue;
            }
            0x56CE4B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE50);
                pc = 0x56CE50;
                continue;
            }
            0x56CE50 => {
                ebp = self.m.r32(ebx.wrapping_add(8));
                fl_a = self.m.r32(ebx.wrapping_add(4)); fl_b = ebp;
                if fl_a <= fl_b { pc = 0x56CE5D; continue; }
                pc = 0x56CE58;
                continue;
            }
            0x56CE58 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE5D);
                pc = 0x56CE5D;
                continue;
            }
            0x56CE5D => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x56CE65; continue; }
                pc = 0x56CE61;
                continue;
            }
            0x56CE61 => {
                fl_a = ebx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56CE6A; continue; }
                pc = 0x56CE65;
                continue;
            }
            0x56CE65 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE6A);
                pc = 0x56CE6A;
                continue;
            }
            0x56CE6A => {
                fl_a = edi; fl_b = ebp;
                if fl_a == fl_b { pc = 0x56CEB9; continue; }
                pc = 0x56CE6E;
                continue;
            }
            0x56CE6E => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x56CE77; continue; }
                pc = 0x56CE72;
                continue;
            }
            0x56CE72 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE77);
                pc = 0x56CE77;
                continue;
            }
            0x56CE77 => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x56CE81; continue; }
                pc = 0x56CE7C;
                continue;
            }
            0x56CE7C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE81);
                pc = 0x56CE81;
                continue;
            }
            0x56CE81 => {
                ecx = self.m.r32(edi);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56CE8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE8A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56CEAA; continue; }
                pc = 0x56CE8E;
                continue;
            }
            0x56CE8E => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x56CE98; continue; }
                pc = 0x56CE93;
                continue;
            }
            0x56CE93 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CE98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CE98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CE98);
                pc = 0x56CE98;
                continue;
            }
            0x56CE98 => {
                ecx = self.m.r32(edi);
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                edx = esi;
                edx = self.m.r32(edx.wrapping_add(0x3D9C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CEAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56CEAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CEAA);
                pc = 0x56CEAA;
                continue;
            }
            0x56CEAA => {
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(8));
                if fl_a < fl_b { pc = 0x56CEB4; continue; }
                pc = 0x56CEAF;
                continue;
            }
            0x56CEAF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CEB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CEB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CDB0, 0x56CEB4);
                pc = 0x56CEB4;
                continue;
            }
            0x56CEB4 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                pc = 0x56CE50;
                continue;
            }
            0x56CEB9 => {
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

    /// WA 0x56cec0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56cec0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56CEC0, 0);
        let mut pc = 0x56CEC0u32;
        loop {
            match pc {
            0x56CEC0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56CEDE; continue; }
                pc = 0x56CED2;
                continue;
            }
            0x56CED2 => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = eax;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x56CEE2; continue; }
                pc = 0x56CEDE;
                continue;
            }
            0x56CEDE => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56CF01;
                continue;
            }
            0x56CEE2 => {
                fl_a = edi; fl_b = eax;
                if fl_a <= fl_b { pc = 0x56CEEB; continue; }
                pc = 0x56CEE6;
                continue;
            }
            0x56CEE6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CEEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CEEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CEC0, 0x56CEEB);
                pc = 0x56CEEB;
                continue;
            }
            0x56CEEB => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x56CEF3; continue; }
                pc = 0x56CEEF;
                continue;
            }
            0x56CEEF => {
                fl_a = ebp; fl_b = esi;
                if fl_a == fl_b { pc = 0x56CEF8; continue; }
                pc = 0x56CEF3;
                continue;
            }
            0x56CEF3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CEF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CEF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CEC0, 0x56CEF8);
                pc = 0x56CEF8;
                continue;
            }
            0x56CEF8 => {
                ebx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_c = (((ebx as i32) >> (2 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (2 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                pc = 0x56CF01;
                continue;
            }
            0x56CF01 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CF11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56cf50(&mut r) { self.gen_bt.push(0x56CF11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CEC0, 0x56CF11);
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                if fl_a <= fl_b { pc = 0x56CF1E; continue; }
                pc = 0x56CF19;
                continue;
            }
            0x56CF19 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CF1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CF1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CEC0, 0x56CF1E);
                pc = 0x56CF1E;
                continue;
            }
            0x56CF1E => {
                self.m.w32(esp.wrapping_add(0x24), (edi));
                edi = edi.wrapping_add(ebx.wrapping_mul(4));
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(8));
                if fl_a > fl_b { pc = 0x56CF2F; continue; }
                pc = 0x56CF2A;
                continue;
            }
            0x56CF2A => {
                fl_a = edi; fl_b = self.m.r32(esi.wrapping_add(4));
                if fl_a >= fl_b { pc = 0x56CF34; continue; }
                pc = 0x56CF2F;
                continue;
            }
            0x56CF2F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CF34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1174(&mut r) { self.gen_bt.push(0x56CF34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CEC0, 0x56CF34);
                pc = 0x56CF34;
                continue;
            }
            0x56CF34 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(eax.wrapping_add(4), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (esi));
                esi = self.m.r32(esp);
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

    /// WA 0x56cf50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56cf50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56CF50, 0);
        let mut pc = 0x56CF50u32;
        loop {
            match pc {
            0x56CF50 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                ecx = self.m.r32(eax);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a != 0 { pc = 0x56CF6C; continue; }
                pc = 0x56CF68;
                continue;
            }
            0x56CF68 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56CF76;
                continue;
            }
            0x56CF6C => {
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edx = ecx;
                pc = 0x56CF76;
                continue;
            }
            0x56CF76 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56CF7E; continue; }
                pc = 0x56CF7A;
                continue;
            }
            0x56CF7A => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56CF86;
                continue;
            }
            0x56CF7E => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x56CF86;
                continue;
            }
            0x56CF86 => {
                esi = 0x3FFFFFFF;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                fl_a = esi; fl_b = 1;
                if fl_a >= fl_b { pc = 0x56CF97; continue; }
                pc = 0x56CF92;
                continue;
            }
            0x56CF92 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56CF97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_44fa30(&mut r) { self.gen_bt.push(0x56CF97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56CF97);
                pc = 0x56CF97;
                continue;
            }
            0x56CF97 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56CF9F; continue; }
                pc = 0x56CF9B;
                continue;
            }
            0x56CF9B => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56CFA7;
                continue;
            }
            0x56CF9F => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x56CFA7;
                continue;
            }
            0x56CFA7 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x56D0B8; continue; }
                pc = 0x56CFB2;
                continue;
            }
            0x56CFB2 => {
                ecx = edx;
                fl_c = (ecx >> (1 - 1)) & 1;
                ecx = (ecx >> (1 & 31));
                fl_a = ecx; fl_b = 0;
                esi = 0x3FFFFFFF;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                fl_a = esi; fl_b = edx;
                if fl_a >= fl_b { pc = 0x56CFCF; continue; }
                pc = 0x56CFC1;
                continue;
            }
            0x56CFC1 => {
                self.m.w32(esp.wrapping_add(0x1C), (0));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x56CFD5;
                continue;
            }
            0x56CFCF => {
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x56CFD5;
                continue;
            }
            0x56CFD5 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56CFDD; continue; }
                pc = 0x56CFD9;
                continue;
            }
            0x56CFD9 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56CFE5;
                continue;
            }
            0x56CFDD => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x56CFE5;
                continue;
            }
            0x56CFE5 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x56D005; continue; }
                pc = 0x56CFEC;
                continue;
            }
            0x56CFEC => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56CFF4; continue; }
                pc = 0x56CFF0;
                continue;
            }
            0x56CFF0 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56CFFC;
                continue;
            }
            0x56CFF4 => {
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                pc = 0x56CFFC;
                continue;
            }
            0x56CFFC => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                edx = ecx;
                pc = 0x56D005;
                continue;
            }
            0x56D005 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x56D01B; continue; }
                pc = 0x56D009;
                continue;
            }
            0x56D009 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D010);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x56D010); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D010);
                edx = eax;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x56D028;
                continue;
            }
            0x56D01B => {
                ecx = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D022);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5902e0(&mut r) { self.gen_bt.push(0x56D022); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D022);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                edx = eax;
                pc = 0x56D028;
                continue;
            }
            0x56D028 => {
                ebp = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = ebp;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(4);
                edi = eax.wrapping_add(edx.wrapping_mul(1));
                if fl_a == 0 { pc = 0x56D04E; continue; }
                pc = 0x56D042;
                continue;
            }
            0x56D042 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D04B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x56D04B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D04B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x56D04E;
                continue;
            }
            0x56D04E => {
                edx = esp.wrapping_add(0x10);
                esi = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D05C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507cb0(&mut r) { self.gen_bt.push(0x56D05C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D05C);
                ecx = self.m.r32(ebx.wrapping_add(8));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56D076; continue; }
                pc = 0x56D066;
                continue;
            }
            0x56D066 => {
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D073);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x56D073); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D073);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x56D076;
                continue;
            }
            0x56D076 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56D081; continue; }
                pc = 0x56D07D;
                continue;
            }
            0x56D07D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56D089;
                continue;
            }
            0x56D081 => {
                esi = self.m.r32(ebx.wrapping_add(8));
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                fl_c = (((esi as i32) >> (2 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (2 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                pc = 0x56D089;
                continue;
            }
            0x56D089 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56D096; continue; }
                pc = 0x56D08D;
                continue;
            }
            0x56D08D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D093);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56D093); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D093);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56D096;
                continue;
            }
            0x56D096 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = eax.wrapping_add(edx.wrapping_mul(4));
                edx = eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0xC), (ecx));
                self.m.w32(ebx.wrapping_add(8), (edx));
                self.m.w32(ebx.wrapping_add(4), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56D0B8 => {
                esi = self.m.r32(ebx.wrapping_add(8));
                ebp = self.m.r32(esp.wrapping_add(0x24));
                eax = esi;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = esi;
                if fl_a >= fl_b { pc = 0x56D117; continue; }
                pc = 0x56D0CD;
                continue;
            }
            0x56D0CD => {
                ecx = ebp.wrapping_add(4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D0D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_597b50(&mut r) { self.gen_bt.push(0x56D0D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D0D6);
                edi = self.m.r32(ebx.wrapping_add(8));
                ecx = edi;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                fl_c = (((ecx as i32) >> (2 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (2 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                esi = 1;
                fl_a = esi; fl_b = ecx;
                esi = esi.wrapping_sub(ecx);
                edx = esp.wrapping_add(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D0F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507cb0(&mut r) { self.gen_bt.push(0x56D0F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D0F0);
                let addo = 4;
                { let v = (self.m.r32(ebx.wrapping_add(8)).wrapping_add(4)); self.m.w32(ebx.wrapping_add(8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(8)); fl_b = addo;
                ebx = self.m.r32(ebx.wrapping_add(8));
                ecx = ebx.wrapping_sub(4);
                fl_a = ebp; fl_b = ecx;
                eax = ebp;
                if fl_a == fl_b { pc = 0x56D15E; continue; }
                pc = 0x56D100;
                continue;
            }
            0x56D100 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(eax, (edx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if fl_a != fl_b { pc = 0x56D100; continue; }
                pc = 0x56D10D;
                continue;
            }
            0x56D10D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56D117 => {
                edi = esi.wrapping_sub(4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D122);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_597b50(&mut r) { self.gen_bt.push(0x56D122); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D122);
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                fl_c = (((edi as i32) >> (2 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (2 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebx.wrapping_add(8), (eax));
                if (fl_a as i32) <= 0 { pc = 0x56D143; continue; }
                pc = 0x56D12E;
                continue;
            }
            0x56D12E => {
                eax = edi.wrapping_mul(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D140);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d11ff(&mut r) { self.gen_bt.push(0x56D140); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56CF50, 0x56D140);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x56D143;
                continue;
            }
            0x56D143 => {
                eax = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = eax;
                if fl_a == fl_b { pc = 0x56D15E; continue; }
                pc = 0x56D14A;
                continue;
            }
            0x56D14A => {
                pc = 0x56D150;
                continue;
            }
            0x56D150 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebp, (ecx));
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = eax;
                if fl_a != fl_b { pc = 0x56D150; continue; }
                pc = 0x56D15E;
                continue;
            }
            0x56D15E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56d170 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d170(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D170, 0);
        let mut pc = 0x56D170u32;
        loop {
            match pc {
            0x56D170 => {
                eax = self.m.r32(0x7A0884);
                eax = self.m.r32(eax.wrapping_add(0x44));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 2;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56d180 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d180(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D180, 0);
        let mut pc = 0x56D180u32;
        loop {
            match pc {
            0x56D180 => {
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0x48));
                edx = ecx.wrapping_add(1);
                fl_a = esp; fl_b = 0x400;
                esp = esp.wrapping_sub(0x400);
                self.m.w32(eax.wrapping_add(0x44), (0));
                self.m.w32(eax.wrapping_add(0x48), (edx));
                eax = self.m.r32(0x7749A0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xEF40;
                eax = eax.wrapping_add(0xEF40);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(8);
                { let v = 0x66A2D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D1B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x56D1B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56D180, 0x56D1B6);
                edx = self.m.r32(0x7A0884);
                eax = self.m.r32(edx.wrapping_add(0x4C));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D1CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56c6f0(&mut r) { self.gen_bt.push(0x56D1CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56D180, 0x56D1CD);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                let addo = 0x400;
                esp = esp.wrapping_add(0x400);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// DDNetGameWrapper ctor
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d1f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D1F0, 0);
        let mut pc = 0x56D1F0u32;
        loop {
            match pc {
            0x56D1F0 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi.wrapping_add(4);
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(esi, (0x66A2DC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax, (0x676318));
                self.m.w32(eax.wrapping_add(4), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D228);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_598f80(&mut r) { self.gen_bt.push(0x56D228); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56D1F0, 0x56D228);
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x56d240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D240, 0);
        let mut pc = 0x56D240u32;
        loop {
            match pc {
            0x56D240 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x66A2DC));
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                self.m.w32(esi.wrapping_add(4), (0x676318));
                if fl_a == fl_b { pc = 0x56D26D; continue; }
                pc = 0x56D256;
                continue;
            }
            0x56D256 => {
                eax = self.m.r32(esi.wrapping_add(8));
                ecx = self.m.r32(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D264);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56D264); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56D240, 0x56D264);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56D256; continue; }
                pc = 0x56D26D;
                continue;
            }
            0x56D26D => {
                self.m.w32(esi, (0x664178));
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

    /// WA 0x56d280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D280, 0);
        let mut pc = 0x56D280u32;
        loop {
            match pc {
            0x56D280 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = 0x2A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ecx.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D28F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5990f0(&mut r) { self.gen_bt.push(0x56D28F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56D280, 0x56D28F);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56d2a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d2a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D2A0, 0);
        let mut pc = 0x56D2A0u32;
        loop {
            match pc {
            0x56D2A0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D2A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56d240(&mut r) { self.gen_bt.push(0x56D2A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56D2A0, 0x56D2A8);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x56D2B8; continue; }
                pc = 0x56D2AF;
                continue;
            }
            0x56D2AF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D2B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56D2B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56D2A0, 0x56D2B5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56D2B8;
                continue;
            }
            0x56D2B8 => {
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

    /// WA 0x56d2c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d2c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D2C0, 0);
        let mut pc = 0x56D2C0u32;
        loop {
            match pc {
            0x56D2C0 => {
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x66A2F8));
                if fl_a == 0 { pc = 0x56D2D9; continue; }
                pc = 0x56D2D0;
                continue;
            }
            0x56D2D0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56D2D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56D2D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56D2C0, 0x56D2D6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56D2D9;
                continue;
            }
            0x56D2D9 => {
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

    /// WA 0x56d2e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d2e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D2E0, 0);
        let mut pc = 0x56D2E0u32;
        loop {
            match pc {
            0x56D2E0 => {
                eax = self.m.r32(0x7A0884);
                edx = self.m.r32(eax.wrapping_add(0x78));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi, (edx));
                edx = self.m.r32(eax.wrapping_add(0x7C));
                esi = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esi, (edx));
                edx = self.m.r32(ecx.wrapping_add(4));
                edx = edx & self.m.r32(eax.wrapping_add(0x88));
                fl_a = edx; fl_b = 0;
                esi = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(esi, (edx));
                eax = self.m.r32(eax.wrapping_add(0x88));
                eax = !eax;
                { let v = (self.m.r32(ecx.wrapping_add(4)) | eax); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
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

    /// WA 0x56d320 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d320(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D320, 0);
        let mut pc = 0x56D320u32;
        loop {
            match pc {
            0x56D320 => {
                eax = self.m.r32(0x7A0884);
                edx = self.m.r32(eax.wrapping_add(0x88));
                edx = edx & self.m.r32(esp.wrapping_add(4));
                fl_a = edx; fl_b = 0;
                edx = !edx;
                { let v = (self.m.r32(ecx.wrapping_add(4)) & edx); self.m.w32(ecx.wrapping_add(4), v); }
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56d340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56d340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56D340, 0);
        let mut pc = 0x56D340u32;
        loop {
            match pc {
            0x56D340 => {
                eax = self.m.r32(0x7A0884);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x78), (ecx));
                self.m.w32(eax.wrapping_add(0x7C), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// GameSession::AdvanceFrame 0x56DDC0
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56ddc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56DDC0, 0);
        let mut pc = 0x56DDC0u32;
        loop {
            match pc {
            0x56DDC0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(0x7A0884);
                eax = self.m.r32(esi.wrapping_add(0x90));
                eax = eax | self.m.r32(esi.wrapping_add(0x94));
                fl_a = eax; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x56DE2E; continue; }
                pc = 0x56DDE1;
                continue;
            }
            0x56DDE1 => {
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A39C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DDEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56DDEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DDC0, 0x56DDEC);
                edx = self.m.r32(esi.wrapping_add(0x9C));
                edi = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esi.wrapping_add(0x98));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = edi;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebx & 3;
                fl_a = ebx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DE0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x56DE0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DDC0, 0x56DE0D);
                ecx = self.m.r32(esi.wrapping_add(0x94));
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esi.wrapping_add(0xA0));
                ebp = ebp.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                edx = self.m.r32(esi.wrapping_add(0x90));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x56DE72;
                continue;
            }
            0x56DE2E => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DE34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56DE34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DDC0, 0x56DE34);
                ecx = self.m.r32(esi.wrapping_add(0x98));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x9C));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DE55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x56DE55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DDC0, 0x56DE55);
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                ebp = ebp.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                eax = edi;
                edx = 0x3E8;
                { let p = (eax as u64) * (edx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF4240; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0xA0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x56DE72;
                continue;
            }
            0x56DE72 => {
                self.m.w32(esi.wrapping_add(0x98), (ebx));
                self.m.w32(esi.wrapping_add(0x9C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DE83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_529160(&mut r) { self.gen_bt.push(0x56DE83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DDC0, 0x56DE83);
                ecx = self.m.r32(esi.wrapping_add(0xA0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x24));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DE90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56DE90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DDC0, 0x56DE90);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x56df90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56df90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56DF90, 0);
        let mut pc = 0x56DF90u32;
        loop {
            match pc {
            0x56DF90 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DF98);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56dfb0(&mut r) { self.gen_bt.push(0x56DF98); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DF90, 0x56DF98);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x56DFA8; continue; }
                pc = 0x56DF9F;
                continue;
            }
            0x56DF9F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DFA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56DFA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DF90, 0x56DFA5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56DFA8;
                continue;
            }
            0x56DFA8 => {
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

    /// WA 0x56dfb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56dfb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56DFB0, 0);
        let mut pc = 0x56DFB0u32;
        loop {
            match pc {
            0x56DFB0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AB58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x66A30C));
                eax = esi;
                self.m.w32(esp.wrapping_add(0x10), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DFE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_528cd0(&mut r) { self.gen_bt.push(0x56DFE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DFB0, 0x56DFE2);
                eax = self.m.r32(0x7A0884);
                fl_a = self.m.r32(eax.wrapping_add(0x5C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56DFF4; continue; }
                pc = 0x56DFED;
                continue;
            }
            0x56DFED => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DFF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570a90(&mut r) { self.gen_bt.push(0x56DFF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DFB0, 0x56DFF4);
                pc = 0x56DFF4;
                continue;
            }
            0x56DFF4 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56DFFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56e090(&mut r) { self.gen_bt.push(0x56DFFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DFB0, 0x56DFFB);
                eax = self.m.r32(esi.wrapping_add(0x4B8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56E00E; continue; }
                pc = 0x56E005;
                continue;
            }
            0x56E005 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E00B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x56E00B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DFB0, 0x56E00B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56E00E;
                continue;
            }
            0x56E00E => {
                eax = self.m.r32(esi.wrapping_add(0x4BC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56E021; continue; }
                pc = 0x56E018;
                continue;
            }
            0x56E018 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E01E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d399b(&mut r) { self.gen_bt.push(0x56E01E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56DFB0, 0x56E01E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56E021;
                continue;
            }
            0x56E021 => {
                ecx = self.m.r32(esp.wrapping_add(8));
                self.m.w32(esi, (0x665560));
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

    /// render_frame
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56e040(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56E040, 0);
        let mut pc = 0x56E040u32;
        loop {
            match pc {
            0x56E040 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E04F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_533dc0(&mut r) { self.gen_bt.push(0x56E04F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E040, 0x56E04F);
                edi = self.m.r32(esi.wrapping_add(0x4CC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E05A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57cba0(&mut r) { self.gen_bt.push(0x56E05A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E040, 0x56E05A);
                eax = self.m.r32(0x7A0884);
                fl_a = self.m.r32(eax.wrapping_add(0x64)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56E084; continue; }
                pc = 0x56E065;
                continue;
            }
            0x56E065 => {
                eax = self.m.r32(eax.wrapping_add(0xAC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E071);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56cdb0(&mut r) { self.gen_bt.push(0x56E071); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E040, 0x56E071);
                ecx = self.m.r32(0x7A0884);
                ecx = self.m.r32(ecx.wrapping_add(0xAC));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x68));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E084);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E084); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E040, 0x56E084);
                pc = 0x56E084;
                continue;
            }
            0x56E084 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x56e090 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56e090(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56E090, 0);
        let mut pc = 0x56E090u32;
        loop {
            match pc {
            0x56E090 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E09B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570a20(&mut r) { self.gen_bt.push(0x56E09B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E09B);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E0A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5709a0(&mut r) { self.gen_bt.push(0x56E0A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E0A0);
                eax = self.m.r32(edi.wrapping_add(0x488));
                esi = self.m.r32(eax.wrapping_add(0x50C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56E0C2; continue; }
                pc = 0x56E0B0;
                continue;
            }
            0x56E0B0 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E0B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56E0B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E0B9);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E0BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56E0BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E0BF);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x56E0C2;
                continue;
            }
            0x56E0C2 => {
                edx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56E0D7; continue; }
                pc = 0x56E0CF;
                continue;
            }
            0x56E0CF => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E0D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E0D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E0D7);
                pc = 0x56E0D7;
                continue;
            }
            0x56E0D7 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x138));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56E0F0; continue; }
                pc = 0x56E0E7;
                continue;
            }
            0x56E0E7 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E0F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E0F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E0F0);
                pc = 0x56E0F0;
                continue;
            }
            0x56E0F0 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x30));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56E106; continue; }
                pc = 0x56E0FD;
                continue;
            }
            0x56E0FD => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E106);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E106); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E106);
                pc = 0x56E106;
                continue;
            }
            0x56E106 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x34));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56E11C; continue; }
                pc = 0x56E113;
                continue;
            }
            0x56E113 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E11C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E11C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E11C);
                pc = 0x56E11C;
                continue;
            }
            0x56E11C => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x380));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56E135; continue; }
                pc = 0x56E12C;
                continue;
            }
            0x56E12C => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E135);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E135); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E135);
                pc = 0x56E135;
                continue;
            }
            0x56E135 => {
                esi = 0x38;
                pc = 0x56E140;
                continue;
            }
            0x56E140 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56E156; continue; }
                pc = 0x56E14D;
                continue;
            }
            0x56E14D => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E156);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E156); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E156);
                pc = 0x56E156;
                continue;
            }
            0x56E156 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0xB8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56E140; continue; }
                pc = 0x56E161;
                continue;
            }
            0x56E161 => {
                fl_a = self.m.r32(edi.wrapping_add(0x4C4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56E191; continue; }
                pc = 0x56E16A;
                continue;
            }
            0x56E16A => {
                esi = 0xB8;
                pc = 0x56E170;
                continue;
            }
            0x56E170 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56E186; continue; }
                pc = 0x56E17D;
                continue;
            }
            0x56E17D => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E186);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E186); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E186);
                pc = 0x56E186;
                continue;
            }
            0x56E186 => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0x138;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56E170; continue; }
                pc = 0x56E191;
                continue;
            }
            0x56E191 => {
                ebx = 1;
                esi = 0x468;
                pc = 0x56E1A0;
                continue;
            }
            0x56E1A0 => {
                fl_a = ebx; fl_b = 1;
                if fl_a == fl_b { pc = 0x56E1BA; continue; }
                pc = 0x56E1A5;
                continue;
            }
            0x56E1A5 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(1)));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56E1BA; continue; }
                pc = 0x56E1B2;
                continue;
            }
            0x56E1B2 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E1BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E1BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E1BA);
                pc = 0x56E1BA;
                continue;
            }
            0x56E1BA => {
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = 0x50C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56E1A0; continue; }
                pc = 0x56E1C8;
                continue;
            }
            0x56E1C8 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E1D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53cff0(&mut r) { self.gen_bt.push(0x56E1D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E1D4);
                edx = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E1E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56E1E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E1E3);
                edi = self.m.r32(edi.wrapping_add(0x488));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56E20E; continue; }
                pc = 0x56E1F0;
                continue;
            }
            0x56E1F0 => {
                { let v = 0x4AA060; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(0x73B0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E205);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d1f53(&mut r) { self.gen_bt.push(0x56E205); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E205);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E20B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56E20B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E090, 0x56E20B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56E20E;
                continue;
            }
            0x56E20E => {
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

    /// world_ctor
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56e220(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56E220, 0);
        let mut pc = 0x56E220u32;
        loop {
            match pc {
            0x56E220 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60F615; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x120C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E23F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9540(&mut r) { self.gen_bt.push(0x56E23F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E23F);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1224));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1A4);
                esi = ecx;
                self.m.w16(esp.wrapping_add(0x1A4), (1) as u16);
                self.m.w16(esp.wrapping_add(0x1A6), (0xFE) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E26C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x56E26C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E26C);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = 0x98D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp.wrapping_add(0x8B0), ((ebx & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E280);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56E280); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E280);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x98B8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E291);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E291); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E291);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x1224), (ebx));
                if fl_a == fl_b { pc = 0x56E2AA; continue; }
                pc = 0x56E2A3;
                continue;
            }
            0x56E2A3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E2A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526120(&mut r) { self.gen_bt.push(0x56E2A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E2A8);
                pc = 0x56E2AC;
                continue;
            }
            0x56E2AA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E2AC;
                continue;
            }
            0x56E2AC => {
                ecx = self.m.r32(esp.wrapping_add(0x1230));
                self.m.w32(esp.wrapping_add(0x1224), (0xFFFFFFFF));
                self.m.w32(ebp.wrapping_add(0x488), (eax));
                self.m.w32(eax.wrapping_add(4), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x1234));
                self.m.w32(edx.wrapping_add(8), (eax));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(esp.wrapping_add(0x1238));
                self.m.w32(ecx, (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(esp.wrapping_add(0x123C));
                self.m.w32(eax.wrapping_add(0x10), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x1240));
                self.m.w32(edx.wrapping_add(0x14), (eax));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(esp.wrapping_add(0x1244));
                self.m.w32(ecx.wrapping_add(0x18), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x1C), (esi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x124C));
                self.m.w32(ecx.wrapping_add(0x24), (eax));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(esp.wrapping_add(0x1248));
                self.m.w32(edx.wrapping_add(0x28), (ecx));
                self.m.w32(0x7749A0, (eax));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xF914)); fl_b = ebx;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(eax.wrapping_add(0x7EF8), (ecx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EFC), (1));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_add(0x48C), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x56E3EB; continue; }
                pc = 0x56E386;
                continue;
            }
            0x56E386 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E38D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56E38D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E38D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E39B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E39B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E39B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E3AE; continue; }
                pc = 0x56E3A2;
                continue;
            }
            0x56E3A2 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edi, (edx));
                eax = edi;
                pc = 0x56E3B0;
                continue;
            }
            0x56E3AE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E3B0;
                continue;
            }
            0x56E3B0 => {
                fl_a = esi; fl_b = ebx;
                self.m.w32(ebp.wrapping_add(0x48C), (eax));
                ecx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(4), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(0xD944)) as u32);
                self.m.w8(eax.wrapping_add(0x28), ((edx & 0xFF)) as u8);
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xD946)) as u32);
                self.m.w8(eax.wrapping_add(0x29), ((edx & 0xFF)) as u8);
                if fl_a == fl_b { pc = 0x56E3EB; continue; }
                pc = 0x56E3E2;
                continue;
            }
            0x56E3E2 => {
                eax = self.m.r32(ebp.wrapping_add(0x48C));
                self.m.w32(esi.wrapping_add(0x18), (eax));
                pc = 0x56E3EB;
                continue;
            }
            0x56E3EB => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E3F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_525be0(&mut r) { self.gen_bt.push(0x56E3F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E3F1);
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E3FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56E3FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E3FB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E40C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E40C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E40C);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E427; continue; }
                pc = 0x56E413;
                continue;
            }
            0x56E413 => {
                self.m.w32(esi.wrapping_add(0x194), (ebx));
                self.m.w32(esi, (0x66B280));
                self.m.w32(esi.wrapping_add(0x198), (ebx));
                pc = 0x56E429;
                continue;
            }
            0x56E427 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E429;
                continue;
            }
            0x56E429 => {
                ecx = self.m.r32(esp.wrapping_add(0x124C));
                self.m.w32(ebp.wrapping_add(0x4C0), (esi));
                self.m.w32(ebp.wrapping_add(0x4C4), (ebx));
                fl_a = self.m.r32(ecx.wrapping_add(0xF914)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E453; continue; }
                pc = 0x56E444;
                continue;
            }
            0x56E444 => {
                self.m.w32(esp.wrapping_add(0x38), (0x66A334));
                eax = 1;
                pc = 0x56E45D;
                continue;
            }
            0x56E453 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x40), (0x66A334));
                pc = 0x56E45D;
                continue;
            }
            0x56E45D => {
                fl_a = self.m.r32(ecx.wrapping_add(0xF374)); fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x44), (eax));
                if fl_a == fl_b { pc = 0x56E47B; continue; }
                pc = 0x56E469;
                continue;
            }
            0x56E469 => {
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x38), (0x66A348));
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x3C), (0x66A35C));
                pc = 0x56E48B;
                continue;
            }
            0x56E47B => {
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x38), (0x66A35C));
                self.m.w32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x3C), (0x66A348));
                pc = 0x56E48B;
                continue;
            }
            0x56E48B => {
                eax = self.m.r32(0x66A370);
                ecx = self.m.r32(0x66A374);
                edx = self.m.r32(0x66A378);
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x68), (edx));
                self.m.w32(esp.wrapping_add(0x60), (eax));
                eax = (eax & !0xFFFF) | (((self.m.r16(0x66A37C) as u32)) & 0xFFFF);
                self.m.w32(esp.wrapping_add(0x64), (ecx));
                ecx = (ecx & !0xFF) | (((self.m.r8(0x66A37E) as u32)) & 0xFF);
                edx = esp.wrapping_add(0x6F);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp.wrapping_add(0x74), ((eax & 0xFFFF)) as u16);
                self.m.w8(esp.wrapping_add(0x76), ((ecx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E4CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E4CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E4CA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (0xE));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E4E0;
                continue;
            }
            0x56E4E0 => {
                eax = self.m.r32(esp.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x38));
                edi = self.m.r32(ebp.wrapping_add(0x4C0));
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E4F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x56E4F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E4F9);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(edi.wrapping_add(0x198), (eax));
                if fl_a == fl_b { pc = 0x56E511; continue; }
                pc = 0x56E506;
                continue;
            }
            0x56E506 => {
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E50D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5663e0(&mut r) { self.gen_bt.push(0x56E50D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E50D);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x56E551; continue; }
                pc = 0x56E511;
                continue;
            }
            0x56E511 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 3;
                ebx = (ebx & !0xFF) | (((fl_a >= fl_b) as u32) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                eax = 0x66A380;
                if fl_a != 0 { pc = 0x56E528; continue; }
                pc = 0x56E523;
                continue;
            }
            0x56E523 => {
                eax = 0x66A388;
                pc = 0x56E528;
                continue;
            }
            0x56E528 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(edi.wrapping_mul(1)).wrapping_add(0x64);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E53C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x56E53C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E53C);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if fl_a != 0 { pc = 0x56F840; continue; }
                pc = 0x56E54D;
                continue;
            }
            0x56E54D => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E4E0;
                continue;
            }
            0x56E551 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x44));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x44)));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = 1;
                fl_a = eax; fl_b = esi;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x4C8), (eax));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 0x23;
                fl_a = eax; fl_b = 0;
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56E65C; continue; }
                pc = 0x56E588;
                continue;
            }
            0x56E588 => {
                fl_a = ecx; fl_b = 0xFFFFFFFE;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                { let v = 0x1BC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x31);
                self.m.w8(0x6AF36E, ((eax & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E5A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56E5A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E5A1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x19C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E5B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E5B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E5B2);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E5CD; continue; }
                pc = 0x56E5B9;
                continue;
            }
            0x56E5B9 => {
                self.m.w32(esi.wrapping_add(0x194), (ebx));
                self.m.w32(esi, (0x66B280));
                self.m.w32(esi.wrapping_add(0x198), (ebx));
                pc = 0x56E5CF;
                continue;
            }
            0x56E5CD => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E5CF;
                continue;
            }
            0x56E5CF => {
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AF360; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0x4C4), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E5E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x56E5E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E5E4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x198), (eax));
                if fl_a == fl_b { pc = 0x56E5FC; continue; }
                pc = 0x56E5F1;
                continue;
            }
            0x56E5F1 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E5F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5663e0(&mut r) { self.gen_bt.push(0x56E5F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E5F8);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x56E65C; continue; }
                pc = 0x56E5FC;
                continue;
            }
            0x56E5FC => {
                esi = self.m.r32(ebp.wrapping_add(0x4C4));
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66A334; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E611);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x56E611); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E611);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x198), (eax));
                if fl_a == fl_b { pc = 0x56E629; continue; }
                pc = 0x56E61E;
                continue;
            }
            0x56E61E => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E625);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5663e0(&mut r) { self.gen_bt.push(0x56E625); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E625);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x56E65C; continue; }
                pc = 0x56E629;
                continue;
            }
            0x56E629 => {
                { let v = 0x66A334; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AF360; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x64);
                { let v = 0x66A390; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E642);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x56E642); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E642);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0x681EEC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                edx = esp.wrapping_add(0x60);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E65C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x56E65C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E65C);
                pc = 0x56E65C;
                continue;
            }
            0x56E65C => {
                ecx = self.m.r32(esp.wrapping_add(0x124C));
                fl_a = self.m.r32(ecx.wrapping_add(0xF914)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x56E715; continue; }
                pc = 0x56E66F;
                continue;
            }
            0x56E66F => {
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x56E67F; continue; }
                pc = 0x56E678;
                continue;
            }
            0x56E678 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E67F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570a90(&mut r) { self.gen_bt.push(0x56E67F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E67F);
                pc = 0x56E67F;
                continue;
            }
            0x56E67F => {
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = 0xFE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E693);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E693); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E693);
                eax = self.m.r32(ebp.wrapping_add(0x4C0));
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x7C));
                { let v = 0x66A3A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E6B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E6B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E6B1);
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x5C));
                { let v = 0xFFFFFF9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E6C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E6C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E6C2);
                esi = self.m.r32(ebp.wrapping_add(0x4D0));
                ecx = self.m.r32(esi.wrapping_add(0x3120));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E715; continue; }
                pc = 0x56E6D2;
                continue;
            }
            0x56E6D2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3534)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x56E715; continue; }
                pc = 0x56E6DA;
                continue;
            }
            0x56E6DA => {
                eax = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                ecx = (((self.m.r16(ecx.wrapping_add(2)) as u32) as u16 as i16 as i32) as u32);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x56E6FC; continue; }
                pc = 0x56E6EC;
                continue;
            }
            0x56E6EC => {
                edi = esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x312C);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = 1;
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                pc = 0x56E6FC;
                continue;
            }
            0x56E6FC => {
                eax = self.m.r32(esi.wrapping_add(0x3120));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E70F; continue; }
                pc = 0x56E706;
                continue;
            }
            0x56E706 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E70C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56E70C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E70C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56E70F;
                continue;
            }
            0x56E70F => {
                self.m.w32(esi.wrapping_add(0x3120), (ebx));
                pc = 0x56E715;
                continue;
            }
            0x56E715 => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E71C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570e20(&mut r) { self.gen_bt.push(0x56E71C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E71C);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E72E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E72E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E72E);
                fl_a = self.m.r32(ebp.wrapping_add(0x4C8)); fl_b = ebx;
                ecx = self.m.r32(ebp.wrapping_add(0x4C0));
                esi = eax;
                if fl_a != fl_b { pc = 0x56E741; continue; }
                pc = 0x56E73E;
                continue;
            }
            0x56E73E => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x56E753;
                continue;
            }
            0x56E741 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66A3B4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E74C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x56E74C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E74C);
                edi = eax;
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x56E771; continue; }
                pc = 0x56E752;
                continue;
            }
            0x56E752 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x56E753;
                continue;
            }
            0x56E753 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xF374));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x7308;
                eax = eax.wrapping_add(0x7308);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E76F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570b50(&mut r) { self.gen_bt.push(0x56E76F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E76F);
                pc = 0x56E7B3;
                continue;
            }
            0x56E771 => {
                ebx = 1;
                esi = 0x730C;
                pc = 0x56E780;
                continue;
            }
            0x56E780 => {
                edx = self.m.r32(edi);
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_sub(1);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E78F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E78F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E78F);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)), (eax));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = 0x732C;
                if fl_a <= fl_b { pc = 0x56E780; continue; }
                pc = 0x56E7A6;
                continue;
            }
            0x56E7A6 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E7B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56E7B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E7B1);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E7B3;
                continue;
            }
            0x56E7B3 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x4C4)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E821; continue; }
                pc = 0x56E7BB;
                continue;
            }
            0x56E7BB => {
                { let v = 0x72C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E7C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56E7C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E7C5);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x70C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E7D6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E7D6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E7D6);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E7F8; continue; }
                pc = 0x56E7DD;
                continue;
            }
            0x56E7DD => {
                eax = esi;
                self.m.w16(esi, (1) as u16);
                self.m.w16(esi.wrapping_add(2), (0x5A) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E7EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x56E7EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E7EF);
                self.m.w16(esi.wrapping_add(0x708), ((ebx & 0xFFFF)) as u16);
                pc = 0x56E7FA;
                continue;
            }
            0x56E7F8 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E7FA;
                continue;
            }
            0x56E7FA => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x2C), (esi));
                edx = self.m.r32(ebp.wrapping_add(0x4C4));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                esi = self.m.r32(eax.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x733C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E821);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570b50(&mut r) { self.gen_bt.push(0x56E821); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E821);
                pc = 0x56E821;
                continue;
            }
            0x56E821 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1234)); fl_b = ebx;
                self.m.w32(ebp.wrapping_add(0x4D8), (ebx));
                if fl_a != fl_b { pc = 0x56E834; continue; }
                pc = 0x56E830;
                continue;
            }
            0x56E830 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E852;
                continue;
            }
            0x56E834 => {
                edx = self.m.r32(esp.wrapping_add(0x124C));
                eax = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                ecx = eax.wrapping_mul(8);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx.wrapping_mul(8).wrapping_add(0x7E);
                pc = 0x56E852;
                continue;
            }
            0x56E852 => {
                edx = self.m.r32(esp.wrapping_add(0x124C));
                let addo = 0x2AD;
                eax = eax.wrapping_add(0x2AD);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x4DC), (eax));
                self.m.w32(ebp.wrapping_add(0x4E0), (0xFFFFFF9C));
                self.m.w32(ebp.wrapping_add(0x6EE8), (ebx));
                fl_a = self.m.r32(edx.wrapping_add(0xF914)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x56E8DA; continue; }
                pc = 0x56E87C;
                continue;
            }
            0x56E87C => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E883);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570f30(&mut r) { self.gen_bt.push(0x56E883); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E883);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E8DA; continue; }
                pc = 0x56E88E;
                continue;
            }
            0x56E88E => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E894);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5714b0(&mut r) { self.gen_bt.push(0x56E894); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E894);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E899);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_571a70(&mut r) { self.gen_bt.push(0x56E899); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E899);
                { let v = 0x608; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E8A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x56E8A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E8A3);
                esi = eax;
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56E8CF; continue; }
                pc = 0x56E8AC;
                continue;
            }
            0x56E8AC => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x600; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x604), (eax));
                self.m.w32(esi.wrapping_add(0x600), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E8CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E8CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E8CA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x56E8D1;
                continue;
            }
            0x56E8CF => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E8D1;
                continue;
            }
            0x56E8D1 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0xC), (esi));
                pc = 0x56E8DA;
                continue;
            }
            0x56E8DA => {
                ecx = self.m.r32(ebp.wrapping_add(0x4C0));
                edx = esp.wrapping_add(0x1A4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66A3C0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E8F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x56E8F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E8F2);
                { let v = 0xB64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E8FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56E8FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E8FE);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0xB44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E910);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E910); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E910);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (1));
                if fl_a == 0 { pc = 0x56E96F; continue; }
                pc = 0x56E926;
                continue;
            }
            0x56E926 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = eax.wrapping_add(0x7780);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = eax.wrapping_add(0x777C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x8BC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x4C8));
                edx = esp.wrapping_add(0x64);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = esp.wrapping_add(0x47);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1248));
                let addo = 0xDAAC;
                ecx = ecx.wrapping_add(0xDAAC);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E96D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57acb0(&mut r) { self.gen_bt.push(0x56E96D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E96D);
                pc = 0x56E971;
                continue;
            }
            0x56E96F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E971;
                continue;
            }
            0x56E971 => {
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_add(0x4CC), (eax));
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E991);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56E991); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E991);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E9A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56E9A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E9A0);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (2));
                if fl_a == 0 { pc = 0x56E9DE; continue; }
                pc = 0x56E9B6;
                continue;
            }
            0x56E9B6 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edi = self.m.r32(eax.wrapping_add(0x77C4));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E9D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x56E9D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E9D3);
                self.m.w32(esi, (0x664118));
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                pc = 0x56E9E0;
                continue;
            }
            0x56E9DE => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56E9E0;
                continue;
            }
            0x56E9E0 => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x380), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56E9FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56E9FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56E9FD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EA0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EA0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EA0F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (3));
                if fl_a == 0 { pc = 0x56EA3E; continue; }
                pc = 0x56EA25;
                continue;
            }
            0x56EA25 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x41; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x37;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_sub(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EA3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56EA3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EA3C);
                pc = 0x56EA40;
                continue;
            }
            0x56EA3E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EA40;
                continue;
            }
            0x56EA40 => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x474), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EA5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EA5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EA5D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EA6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EA6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EA6F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (4));
                if fl_a == 0 { pc = 0x56EA9E; continue; }
                pc = 0x56EA85;
                continue;
            }
            0x56EA85 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x30;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_sub(0x24);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EA9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56EA9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EA9C);
                pc = 0x56EAA0;
                continue;
            }
            0x56EA9E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EAA0;
                continue;
            }
            0x56EAA0 => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x46C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EABD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EABD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EABD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EACF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EACF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EACF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (5));
                if fl_a == 0 { pc = 0x56EAFE; continue; }
                pc = 0x56EAE5;
                continue;
            }
            0x56EAE5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x13; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x11;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(9);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EAFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56EAFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EAFC);
                pc = 0x56EB00;
                continue;
            }
            0x56EAFE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EB00;
                continue;
            }
            0x56EB00 => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x470), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EB1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EB1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EB1D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EB2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EB2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EB2F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (6));
                if fl_a == 0 { pc = 0x56EB5E; continue; }
                pc = 0x56EB45;
                continue;
            }
            0x56EB45 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x33; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0xC;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x31);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EB5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56EB5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EB5C);
                pc = 0x56EB60;
                continue;
            }
            0x56EB5E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EB60;
                continue;
            }
            0x56EB60 => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x478), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EB7D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EB7D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EB7D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EB8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EB8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EB8F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (7));
                if fl_a == 0 { pc = 0x56EBBB; continue; }
                pc = 0x56EBA5;
                continue;
            }
            0x56EBA5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(1);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EBB9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56EBB9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EBB9);
                pc = 0x56EBBD;
                continue;
            }
            0x56EBBB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EBBD;
                continue;
            }
            0x56EBBD => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x47C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EBDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EBDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EBDA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EBEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EBEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EBEC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (8));
                if fl_a == 0 { pc = 0x56EC23; continue; }
                pc = 0x56EC02;
                continue;
            }
            0x56EC02 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x173; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x1A2;
                edx = 0x1B;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EC21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56EC21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EC21);
                pc = 0x56EC25;
                continue;
            }
            0x56EC23 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EC25;
                continue;
            }
            0x56EC25 => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x484), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EC42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EC42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EC42);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EC54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EC54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EC54);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (9));
                if fl_a == 0 { pc = 0x56EC8B; continue; }
                pc = 0x56EC6A;
                continue;
            }
            0x56EC6A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1F9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x1EF;
                edx = 0x26;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EC89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56EC89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EC89);
                pc = 0x56EC8D;
                continue;
            }
            0x56EC8B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EC8D;
                continue;
            }
            0x56EC8D => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ecx.wrapping_add(0x488), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ECAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56ECAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ECAA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ECBC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56ECBC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ECBC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (0xA));
                if fl_a == 0 { pc = 0x56ECEB; continue; }
                pc = 0x56ECD2;
                continue;
            }
            0x56ECD2 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x2D;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_sub(0x25);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ECE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56ECE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ECE9);
                pc = 0x56ECED;
                continue;
            }
            0x56ECEB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56ECED;
                continue;
            }
            0x56ECED => {
                self.m.w32(esp.wrapping_add(0x1224), (edi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x480), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x2C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ED10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56ED10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ED10);
                fl_a = ebx & ebx; fl_b = 0;
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x468), (eax));
                if fl_a == 0 { pc = 0x56ED2B; continue; }
                pc = 0x56ED20;
                continue;
            }
            0x56ED20 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ED2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56ED2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ED2B);
                pc = 0x56ED2B;
                continue;
            }
            0x56ED2B => {
                self.m.w32(esp.wrapping_add(0x28), (0));
                self.m.w32(esp.wrapping_add(0x20), (0x38));
                pc = 0x56ED40;
                continue;
            }
            0x56ED40 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xA8);
                { let v = 0x66A3CC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ED57);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x56ED57); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ED57);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                esi = self.m.r32(ebp.wrapping_add(0x4C0));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ED72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56ED72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ED72);
                edi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0xA8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ED81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x56ED81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ED81);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56ED96; continue; }
                pc = 0x56ED85;
                continue;
            }
            0x56ED85 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56ED92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56ED92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56ED92);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56EDC4; continue; }
                pc = 0x56ED96;
                continue;
            }
            0x56ED96 => {
                eax = esp.wrapping_add(0xA4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EDA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x56EDA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EDA3);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x56EDAD; continue; }
                pc = 0x56EDA9;
                continue;
            }
            0x56EDA9 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EDD0;
                continue;
            }
            0x56EDAD => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EDB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x56EDB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EDB6);
                edx = self.m.r32(esi);
                edi = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EDC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56EDC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EDC2);
                pc = 0x56EDCE;
                continue;
            }
            0x56EDC4 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EDCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x56EDCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EDCC);
                edi = eax;
                pc = 0x56EDCE;
                continue;
            }
            0x56EDCE => {
                ecx = edi;
                pc = 0x56EDD0;
                continue;
            }
            0x56EDD0 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)));
                esi = self.m.r32(eax.wrapping_add(0x14));
                ecx = self.m.r32(eax.wrapping_add(0x18));
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebx = eax;
                fl_c = (((ebx as i32) >> (1 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (1 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                edi = ebx.wrapping_sub(0xA);
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x50), (ecx));
                if (fl_a as i32) >= 0 { pc = 0x56EE02; continue; }
                pc = 0x56EE00;
                continue;
            }
            0x56EE00 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EE02;
                continue;
            }
            0x56EE02 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                let addo = 0xFFFFFFF6;
                eax = eax.wrapping_add(0xFFFFFFF6);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if (fl_a as i32) >= 0 { pc = 0x56EE1E; continue; }
                pc = 0x56EE16;
                continue;
            }
            0x56EE16 => {
                self.m.w32(esp.wrapping_add(0x24), (0));
                pc = 0x56EE1E;
                continue;
            }
            0x56EE1E => {
                { let v = 0xBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EE28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EE28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EE28);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EE3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EE3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EE3C);
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (0xB));
                if fl_a == 0 { pc = 0x56EE86; continue; }
                pc = 0x56EE56;
                continue;
            }
            0x56EE56 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x58));
                fl_a = esi; fl_b = edi;
                esi = esi.wrapping_sub(edi);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EE84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_57db20(&mut r) { self.gen_bt.push(0x56EE84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EE84);
                pc = 0x56EE88;
                continue;
            }
            0x56EE86 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EE88;
                continue;
            }
            0x56EE88 => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esp.wrapping_add(0x1224), (0xFFFFFFFF));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x454), (eax));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x2C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56EED1; continue; }
                pc = 0x56EEB1;
                continue;
            }
            0x56EEB1 => {
                ecx = self.m.r32(ebp.wrapping_add(0x4C4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0xA8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EEC4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6300(&mut r) { self.gen_bt.push(0x56EEC4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EEC4);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(esi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x80), (eax));
                pc = 0x56EED1;
                continue;
            }
            0x56EED1 => {
                let addo = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_add(1)); self.m.w32(esp.wrapping_add(0x28), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0xB8;
                self.m.w32(esp.wrapping_add(0x20), (esi));
                if fl_a < fl_b { pc = 0x56ED40; continue; }
                pc = 0x56EEE9;
                continue;
            }
            0x56EEE9 => {
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EEF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EEF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EEF0);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EEFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EEFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EEFF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (0xC));
                if fl_a == 0 { pc = 0x56EF31; continue; }
                pc = 0x56EF15;
                continue;
            }
            0x56EF15 => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                edi = 0x1E0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EF29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x56EF29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EF29);
                self.m.w32(esi, (0x664144));
                pc = 0x56EF33;
                continue;
            }
            0x56EF31 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EF33;
                continue;
            }
            0x56EF33 => {
                ebx = ebx | 0xFFFFFFFF;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edx.wrapping_add(0x138), (esi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EF50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EF50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EF50);
                esi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (eax));
                self.m.w32(esi.wrapping_add(4), (eax));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (0xD));
                if fl_a == 0 { pc = 0x56EFA3; continue; }
                pc = 0x56EF72;
                continue;
            }
            0x56EF72 => {
                { let v = 0x12E0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (0x258));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EF83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56EF83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EF83);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x12C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56EF95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56EF95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56EF95);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (edi));
                self.m.w32(esi, (0));
                pc = 0x56EFA5;
                continue;
            }
            0x56EFA3 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56EFA5;
                continue;
            }
            0x56EFA5 => {
                self.m.w32(esp.wrapping_add(0x1224), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x50C), (esi));
                fl_a = self.m.r32(esp.wrapping_add(0x58)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56F01D; continue; }
                pc = 0x56EFC0;
                continue;
            }
            0x56EFC0 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(esp.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(0x8B4));
                eax = self.m.r32(edx.wrapping_add(0x50C));
                edi = self.m.r32(eax);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(0x8B8));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(ebx.wrapping_mul(8)).wrapping_add(0x8B8)));
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56F014; continue; }
                pc = 0x56EFE4;
                continue;
            }
            0x56EFE4 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56EFFE; continue; }
                pc = 0x56EFEA;
                continue;
            }
            0x56EFEA => {
                esi = self.m.r32(eax.wrapping_add(8));
                pc = 0x56EFF0;
                continue;
            }
            0x56EFF0 => {
                fl_a = self.m.r32(esi); fl_b = ecx;
                if fl_a == fl_b { pc = 0x56F014; continue; }
                pc = 0x56EFF4;
                continue;
            }
            0x56EFF4 => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                let addo = 8;
                esi = esi.wrapping_add(8);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56EFF0; continue; }
                pc = 0x56EFFE;
                continue;
            }
            0x56EFFE => {
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edx.wrapping_add(edi.wrapping_mul(8)), (ecx));
                ecx = self.m.r32(eax);
                edx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(8)).wrapping_add(4), (1));
                let addo = 1;
                { let v = (self.m.r32(eax).wrapping_add(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x56F014;
                continue;
            }
            0x56F014 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x58));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56EFC0; continue; }
                pc = 0x56F01D;
                continue;
            }
            0x56F01D => {
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F024);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5717a0(&mut r) { self.gen_bt.push(0x56F024); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F024);
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F02B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5717a0(&mut r) { self.gen_bt.push(0x56F02B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F02B);
                eax = self.m.r32(ebp.wrapping_add(0x4CC));
                ebx = self.m.r32(eax.wrapping_add(0xB38));
                edi = self.m.r32(ebp.wrapping_add(0x4C0));
                esi = self.m.r32(eax.wrapping_add(0xB34));
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax);
                { let v = 0x1D88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AD2C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x643F2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F062);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F062); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F062);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 8;
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                { let v = 0x6AF048; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x643F2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x10;
                fl_a = edx; fl_b = 0;
                self.m.w32(0x6AF050, (edx));
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax);
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F09B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F09B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F09B);
                eax = self.m.r32(ebp);
                edx = self.m.r32(eax);
                { let v = 0x2F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6AF060; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x643F2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F0B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F0B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F0B6);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F0C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F0C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F0C8);
                fl_a = (((self.m.r8(esp.wrapping_add(0x33)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edi = (((self.m.r16(eax.wrapping_add(0x606)) as u32) as u16 as i16 as i32) as u32);
                if fl_a == fl_b { pc = 0x56F10F; continue; }
                pc = 0x56F0D6;
                continue;
            }
            0x56F0D6 => {
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x94));
                { let v = 0x66A3DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F0F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F0F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F0F3);
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x7C));
                { let v = 0x66A3E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F10F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F10F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F10F);
                pc = 0x56F10F;
                continue;
            }
            0x56F10F => {
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x94));
                { let v = 0x66A3F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x26C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F12C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F12C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F12C);
                fl_a = edi; fl_b = 0x60;
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x34), (0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56F1E1; continue; }
                pc = 0x56F142;
                continue;
            }
            0x56F142 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x77C4)); fl_b = 0x2B8;
                if fl_a != fl_b { pc = 0x56F1E1; continue; }
                pc = 0x56F158;
                continue;
            }
            0x56F158 => {
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F164);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F164); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F164);
                edi = eax;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66A410;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F171);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x56F171); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F171);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56F186; continue; }
                pc = 0x56F175;
                continue;
            }
            0x56F175 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F182);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F182); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F182);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56F1C9; continue; }
                pc = 0x56F186;
                continue;
            }
            0x56F186 => {
                { let v = 0x66A410; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F190);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x56F190); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F190);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x56F1A6; continue; }
                pc = 0x56F196;
                continue;
            }
            0x56F196 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x30), (edi));
                pc = 0x56F6FC;
                continue;
            }
            0x56F1A6 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F1AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x56F1AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F1AF);
                edi = eax;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F1BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F1BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F1BB);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x30), (edi));
                pc = 0x56F6FC;
                continue;
            }
            0x56F1C9 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F1D1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x56F1D1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F1D1);
                edi = eax;
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x30), (edi));
                pc = 0x56F6FC;
                continue;
            }
            0x56F1E1 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                eax = esp.wrapping_add(0x1A4);
                self.m.w16(esp.wrapping_add(0x1A4), ((ebx & 0xFFFF)) as u16);
                self.m.w16(esp.wrapping_add(0x1A6), (0xFF) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F201);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5411a0(&mut r) { self.gen_bt.push(0x56F201); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F201);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w16(esp.wrapping_add(0x8B0), ((ebx & 0xFFFF)) as u16);
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F21B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F21B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F21B);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66A410;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F22A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x56F22A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F22A);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x56F23F; continue; }
                pc = 0x56F22E;
                continue;
            }
            0x56F22E => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F23B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F23B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F23B);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x56F279; continue; }
                pc = 0x56F23F;
                continue;
            }
            0x56F23F => {
                { let v = 0x66A410; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F249);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x56F249); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F249);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x56F255; continue; }
                pc = 0x56F24F;
                continue;
            }
            0x56F24F => {
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x56F28A;
                continue;
            }
            0x56F255 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1AC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F265);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x56F265); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F265);
                edx = self.m.r32(ebx);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F273);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F273); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F273);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x56F286;
                continue;
            }
            0x56F279 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1A8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F286);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x56F286); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F286);
                pc = 0x56F286;
                continue;
            }
            0x56F286 => {
                self.m.w32(esp.wrapping_add(0x28), (eax));
                pc = 0x56F28A;
                continue;
            }
            0x56F28A => {
                eax = (((self.m.r16(esp.wrapping_add(0x7AA)) as u32) as u16 as i16 as i32) as u32);
                ebx = 0x70;
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56F29F; continue; }
                pc = 0x56F29D;
                continue;
            }
            0x56F29D => {
                ebx = eax;
                pc = 0x56F29F;
                continue;
            }
            0x56F29F => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x56F301; continue; }
                pc = 0x56F2A3;
                continue;
            }
            0x56F2A3 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                pc = 0x56F2B0;
                continue;
            }
            0x56F2B0 => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56F2B3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = (((self.m.r16(esp.wrapping_add(0x1A4)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56F2E2; continue; }
                pc = 0x56F2C1;
                continue;
            }
            0x56F2C1 => {
                ecx = (((self.m.r16(esp.wrapping_add(0x1A6)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56F2E2; continue; }
                pc = 0x56F2CD;
                continue;
            }
            0x56F2CD => {
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x5A8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x56F2E2; continue; }
                pc = 0x56F2D7;
                continue;
            }
            0x56F2D7 => {
                edx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1A8));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                pc = 0x56F2E2;
                continue;
            }
            0x56F2E2 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F2F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5412b0(&mut r) { self.gen_bt.push(0x56F2F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F2F0);
                eax = (((self.m.r16(esp.wrapping_add(0x7AA)) as u32) as u16 as i16 as i32) as u32);
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x18), v); }
                if fl_a != fl_b { pc = 0x56F2B0; continue; }
                pc = 0x56F301;
                continue;
            }
            0x56F301 => {
                eax = (((self.m.r16(esp.wrapping_add(0x7AA)) as u32) as u16 as i16 as i32) as u32);
                fl_a = ebx; fl_b = eax;
                if fl_a != fl_b { pc = 0x56F371; continue; }
                pc = 0x56F30D;
                continue;
            }
            0x56F30D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66A410;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F318);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x56F318); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F318);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56F32D; continue; }
                pc = 0x56F31C;
                continue;
            }
            0x56F31C => {
                edx = self.m.r32(esi);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F329);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F329); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F329);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56F35C; continue; }
                pc = 0x56F32D;
                continue;
            }
            0x56F32D => {
                { let v = 0x66A410; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F337);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x56F337); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F337);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x56F341; continue; }
                pc = 0x56F33D;
                continue;
            }
            0x56F33D => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56F368;
                continue;
            }
            0x56F341 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F34E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x56F34E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F34E);
                edx = self.m.r32(esi);
                edi = eax;
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F35A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F35A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F35A);
                pc = 0x56F368;
                continue;
            }
            0x56F35C => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F366);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x56F366); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F366);
                edi = eax;
                pc = 0x56F368;
                continue;
            }
            0x56F368 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x34), (edi));
                pc = 0x56F371;
                continue;
            }
            0x56F371 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(edx.wrapping_add(0x18));
                ebx = self.m.r32(esp.wrapping_add(0x14));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = esp.wrapping_add(0x5C);
                self.m.w16(esp.wrapping_add(0x3E), ((ecx & 0xFFFF)) as u16);
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x50), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (7));
                pc = 0x56F3A0;
                continue;
            }
            0x56F3A0 => {
                eax = 0xAAAAAAAB;
                { let p = (eax as u64) * (self.m.r32(esp.wrapping_add(0x18)) as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (2 - 1)) & 1;
                edx = (edx >> (2 & 31));
                fl_a = edx; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                eax = edx.wrapping_add(1);
                fl_a = edx; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                self.m.w32(esp.wrapping_add(0x44), (edi));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56F440; continue; }
                pc = 0x56F3C5;
                continue;
            }
            0x56F3C5 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56F3D0;
                continue;
            }
            0x56F3D0 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x24));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F3E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F3E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F3E1);
                ecx = (((self.m.r16(esp.wrapping_add(0x1A4)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56F40A; continue; }
                pc = 0x56F3ED;
                continue;
            }
            0x56F3ED => {
                ecx = (((self.m.r16(esp.wrapping_add(0x1A6)) as u32) as u16 as i16 as i32) as u32);
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x56F40A; continue; }
                pc = 0x56F3F9;
                continue;
            }
            0x56F3F9 => {
                fl_a = (((self.m.r8(esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x5A8)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x56F40A; continue; }
                pc = 0x56F403;
                continue;
            }
            0x56F403 => {
                ebx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1A8));
                pc = 0x56F40A;
                continue;
            }
            0x56F40A => {
                edx = (ebx & 0xFF);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = ebx;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                edx = ebx;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                ecx = (eax & 0xFF);
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x2C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x2C)); fl_b = addo;
                eax = (edx & 0xFF);
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x44)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x44), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56F3D0; continue; }
                pc = 0x56F42F;
                continue;
            }
            0x56F42F => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x4C));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56F3C5; continue; }
                pc = 0x56F440;
                continue;
            }
            0x56F440 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w16(esp.wrapping_add(0x3A), ((eax & 0xFFFF)) as u16);
                eax = self.m.r32(esp.wrapping_add(0x44));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 4)) as u32 & 1;
                edi = edi.wrapping_shl(4 & 31);
                fl_a = edi; fl_b = 0;
                self.m.w16(esp.wrapping_add(0x3C), ((eax & 0xFFFF)) as u16);
                eax = self.m.r32(esp.wrapping_add(0x50));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w16(esp.wrapping_add(0x38), ((edi & 0xFFFF)) as u16);
                ecx = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(eax.wrapping_add(4), (edx));
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x1C)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x1C), v); }
                self.m.w32(esp.wrapping_add(0x50), (eax));
                if fl_a != fl_b { pc = 0x56F3A0; continue; }
                pc = 0x56F48B;
                continue;
            }
            0x56F48B => {
                eax = self.m.r32(esp.wrapping_add(0x60));
                ecx = self.m.r32(esp.wrapping_add(0x5C));
                edi = self.m.r32(esp.wrapping_add(0x20));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F4A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541420(&mut r) { self.gen_bt.push(0x56F4A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F4A3);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x60);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F4AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541230(&mut r) { self.gen_bt.push(0x56F4AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F4AD);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ebx = self.m.r32(edx.wrapping_add(0x77C4));
                let addo = 0xDC;
                ebx = ebx.wrapping_add(0xDC);
                fl_a = ebx; fl_b = addo;
                { let v = 0x44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x50), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F4CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56F4CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F4CA);
                esi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi, (eax));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(8), (eax));
                self.m.w32(esi.wrapping_add(0xC), (eax));
                self.m.w32(esi.wrapping_add(0x10), (eax));
                self.m.w32(esi.wrapping_add(0x14), (eax));
                self.m.w32(esi.wrapping_add(0x18), (eax));
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x34), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1224), (0xE));
                if fl_a == 0 { pc = 0x56F563; continue; }
                pc = 0x56F4FE;
                continue;
            }
            0x56F4FE => {
                edi = ebx;
                fl_c = ((edi as u64) >> (32 - 9)) as u32 & 1;
                edi = edi.wrapping_shl(9 & 31);
                fl_a = edi; fl_b = 0;
                eax = edi.wrapping_add(3);
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(8), (0x40));
                self.m.w32(esi.wrapping_add(0xC), (ebx));
                self.m.w32(esi.wrapping_add(4), (0x200));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F523);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x56F523); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F523);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F534);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56F534); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F534);
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                eax = eax.wrapping_mul(ebx);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F54B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56F54B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F54B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (edi));
                self.m.w32(esi.wrapping_add(0x10), (edi));
                self.m.w32(esi.wrapping_add(0x14), (edi));
                self.m.w32(esi.wrapping_add(0x18), (0x40));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                pc = 0x56F567;
                continue;
            }
            0x56F563 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56F567;
                continue;
            }
            0x56F567 => {
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = ebx; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x1C), (esi));
                self.m.w32(esp.wrapping_add(0x1224), (0xFFFFFFFF));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56F6BA; continue; }
                pc = 0x56F594;
                continue;
            }
            0x56F594 => {
                self.m.w32(esp.wrapping_add(0x18), (edi));
                pc = 0x56F598;
                continue;
            }
            0x56F598 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56F59D)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edi = self.m.r32(esp.wrapping_add(0x24));
                ecx = eax;
                ecx = ecx.wrapping_mul(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                fl_a = eax; fl_b = 6;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56F5C4; continue; }
                pc = 0x56F5B1;
                continue;
            }
            0x56F5B1 => {
                eax = self.m.r32(esp.wrapping_add(0x8C));
                ecx = self.m.r32(esp.wrapping_add(0x90));
                pc = 0x56F698;
                continue;
            }
            0x56F5C4 => {
                ecx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x5C));
                edx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x60));
                ebx = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x64));
                eax = self.m.r32(esp.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x68));
                self.m.w32(esp.wrapping_add(0x48), (eax));
                self.m.w32(esp.wrapping_add(0x54), (edx));
                edx = (ecx & 0xFFFF);
                eax = (ebx & 0xFFFF);
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x2C)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56F5E8)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = eax;
                eax = (ecx & 0xFFFF);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_c = (ecx >> (16 - 1)) & 1;
                ecx = (ecx >> (0x10 & 31));
                fl_a = ecx; fl_b = 0;
                eax = ebx;
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x2C)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56F601)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebx = (self.m.r16(esp.wrapping_add(0x54)) as u32);
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                ecx = eax;
                eax = (self.m.r16(esp.wrapping_add(0x48)) as u32);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                eax = eax.wrapping_mul(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esp.wrapping_add(0x2C)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x56F61B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = self.m.r32(esp.wrapping_add(0x34));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = ecx; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xFF00;
                if fl_a <= fl_b { pc = 0x56F63E; continue; }
                pc = 0x56F62C;
                continue;
            }
            0x56F62C => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFF00;
                fl_a = edx; fl_b = 0;
                eax = edx;
                pc = 0x56F63E;
                continue;
            }
            0x56F63E => {
                fl_a = ecx; fl_b = 0xFF00;
                if fl_a <= fl_b { pc = 0x56F658; continue; }
                pc = 0x56F646;
                continue;
            }
            0x56F646 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFF00;
                fl_a = edx; fl_b = 0;
                ecx = edx;
                pc = 0x56F658;
                continue;
            }
            0x56F658 => {
                fl_a = esi; fl_b = 0xFF00;
                if fl_a <= fl_b { pc = 0x56F672; continue; }
                pc = 0x56F660;
                continue;
            }
            0x56F660 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                edx = (edx & !0xFF) | ((((fl_a as i32) < 0) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0xFF00;
                fl_a = edx; fl_b = 0;
                esi = edx;
                pc = 0x56F672;
                continue;
            }
            0x56F672 => {
                ebx = self.m.r32(esp.wrapping_add(0x4C));
                self.m.w16(esp.wrapping_add(0x38), ((esi & 0xFFFF)) as u16);
                esi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w16(esp.wrapping_add(0x3A), ((ecx & 0xFFFF)) as u16);
                self.m.w16(esp.wrapping_add(0x3C), ((eax & 0xFFFF)) as u16);
                eax = self.m.r32(esp.wrapping_add(0x38));
                self.m.w16(esp.wrapping_add(0x3E), (0) as u16);
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                pc = 0x56F698;
                continue;
            }
            0x56F698 => {
                edi = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F6A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f91c0(&mut r) { self.gen_bt.push(0x56F6A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F6A4);
                let addo = 6;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(6)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56F598; continue; }
                pc = 0x56F6B8;
                continue;
            }
            0x56F6B8 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56F6BA;
                continue;
            }
            0x56F6BA => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F6C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523e90(&mut r) { self.gen_bt.push(0x56F6C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F6C5);
                fl_a = esi; fl_b = edi;
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x30), (eax));
                if fl_a == fl_b { pc = 0x56F6EB; continue; }
                pc = 0x56F6D2;
                continue;
            }
            0x56F6D2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = edi;
                if fl_a != fl_b { pc = 0x56F6E2; continue; }
                pc = 0x56F6D7;
                continue;
            }
            0x56F6D7 => {
                edx = self.m.r32(esi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F6DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56F6DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F6DF);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56F6E2;
                continue;
            }
            0x56F6E2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F6E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x56F6E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F6E8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x56F6EB;
                continue;
            }
            0x56F6EB => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F6F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F6F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F6F8);
                ebx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x56F6FC;
                continue;
            }
            0x56F6FC => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F70E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F70E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F70E);
                edi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66A420;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F71B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_566520(&mut r) { self.gen_bt.push(0x56F71B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F71B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56F730; continue; }
                pc = 0x56F71F;
                continue;
            }
            0x56F71F => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F72C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F72C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F72C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x56F75D; continue; }
                pc = 0x56F730;
                continue;
            }
            0x56F730 => {
                { let v = 0x66A420; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F73C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5666d0(&mut r) { self.gen_bt.push(0x56F73C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F73C);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x56F746; continue; }
                pc = 0x56F742;
                continue;
            }
            0x56F742 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x56F767;
                continue;
            }
            0x56F746 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F74F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5f80(&mut r) { self.gen_bt.push(0x56F74F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F74F);
                esi = eax;
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F75B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F75B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F75B);
                pc = 0x56F767;
                continue;
            }
            0x56F75D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F765);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f5e80(&mut r) { self.gen_bt.push(0x56F765); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F765);
                esi = eax;
                pc = 0x56F767;
                continue;
            }
            0x56F767 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x10));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F774);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F774); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F774);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7338), (eax));
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F78B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F78B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F78B);
                ecx = self.m.r32(ebp.wrapping_add(0x4C4));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_add(0x4C0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F7A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53d0e0(&mut r) { self.gen_bt.push(0x56F7A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F7A4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F7AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5706d0(&mut r) { self.gen_bt.push(0x56F7AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F7AA);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F7B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5703e0(&mut r) { self.gen_bt.push(0x56F7B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F7B0);
                ecx = self.m.r32(ebp.wrapping_add(0x4C0));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56F7C3; continue; }
                pc = 0x56F7BA;
                continue;
            }
            0x56F7BA => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F7C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F7C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F7C3);
                pc = 0x56F7C3;
                continue;
            }
            0x56F7C3 => {
                eax = self.m.r32(esp.wrapping_add(0x124C));
                fl_a = self.m.r32(eax.wrapping_add(0xF914)); fl_b = 0;
                if fl_a != fl_b { pc = 0x56F7DF; continue; }
                pc = 0x56F7D3;
                continue;
            }
            0x56F7D3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F7DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_56a830(&mut r) { self.gen_bt.push(0x56F7DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F7DF);
                pc = 0x56F7DF;
                continue;
            }
            0x56F7DF => {
                fl_a = (((self.m.r8(0x88E485) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x56F7EF; continue; }
                pc = 0x56F7E8;
                continue;
            }
            0x56F7E8 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F7EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_570a90(&mut r) { self.gen_bt.push(0x56F7EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F7EF);
                pc = 0x56F7EF;
                continue;
            }
            0x56F7EF => {
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x5C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F800);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F800); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F800);
                ecx = self.m.r32(ebp.wrapping_add(0x4D0));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x5C));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F811);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F811); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F811);
                ebp = self.m.r32(ebp.wrapping_add(0x4D0));
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x5C));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F825);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F825); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F825);
                ecx = self.m.r32(esp.wrapping_add(0x121C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x1218;
                esp = esp.wrapping_add(0x1218);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56F840 => {
                { let v = 0x681EEC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                ecx = esp.wrapping_add(0x60);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F857);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x56F857); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56E220, 0x56F857);
                return Err(Gap::Insn(0x56F857));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// GameRuntime::InitReplay (EAX = GameInfo)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56f860(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56F860, 0);
        let mut pc = 0x56F860u32;
        loop {
            match pc {
            0x56F860 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(0xDB08)) as u32)) & 0xFF);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x490), ((eax & 0xFF)) as u8);
                ecx = (ecx & !0xFF) | (((self.m.r8(edi.wrapping_add(0xDB09)) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(0x491), ((ecx & 0xFF)) as u8);
                self.m.w32(esi.wrapping_add(0x4A4), (ebx));
                self.m.w32(esi.wrapping_add(0x4A8), (ebx));
                self.m.w32(esi.wrapping_add(0x4B8), (ebx));
                self.m.w32(esi.wrapping_add(0x4BC), (ebx));
                if fl_a == 0 { pc = 0x56F975; continue; }
                pc = 0x56F8A1;
                continue;
            }
            0x56F8A1 => {
                ebx = self.m.r32(0x61A314);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x88E078; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F8AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F8AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F8AF);
                edx = edi.wrapping_add(0xDB20);
                { let v = 0x64EE58; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F8C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3271(&mut r) { self.gen_bt.push(0x56F8C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F8C0);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = 0x88E17D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = eax;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F8CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x56F8CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F8CC);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4B8), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F8DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56F8DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F8DC);
                edx = self.m.r32(esi.wrapping_add(0x4B8));
                eax = self.m.r32(edi.wrapping_add(0xDB10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x49C), (eax));
                ecx = self.m.r32(edi.wrapping_add(0xDB14));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4A0), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F909);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56F909); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F909);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esi.wrapping_add(0x4B8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F91C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56F91C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F91C);
                eax = self.m.r32(esi.wrapping_add(0x4B8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x3C);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F931);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56F931); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F931);
                edx = self.m.r32(esp.wrapping_add(0x44));
                eax = self.m.r32(esi.wrapping_add(0x4B8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F944);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56F944); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F944);
                let addo = 0x44;
                esp = esp.wrapping_add(0x44);
                fl_a = esp; fl_b = addo;
                { let v = 0x1000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x4E4);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F95A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56F95A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F95A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x14E4), (0));
                self.m.w8(edi.wrapping_add(0xD9DC), (0xC) as u8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56F975 => {
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x56FA0E; continue; }
                pc = 0x56F97D;
                continue;
            }
            0x56F97D => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x66A42C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xDF20;
                edi = edi.wrapping_add(0xDF20);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F990);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d31ad(&mut r) { self.gen_bt.push(0x56F990); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F990);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x4BC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F9A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56F9A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F9A0);
                edx = self.m.r32(esi.wrapping_add(0x4BC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x14;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x49C), (eax));
                self.m.w32(esi.wrapping_add(0x4A0), (eax));
                eax = esp.wrapping_add(0x28);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F9C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56F9C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F9C6);
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esi.wrapping_add(0x4BC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F9D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56F9D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F9D9);
                eax = self.m.r32(esi.wrapping_add(0x4BC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x48);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56F9EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56F9EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56F9EE);
                edx = self.m.r32(esp.wrapping_add(0x50));
                eax = self.m.r32(esp.wrapping_add(0x4C));
                let addo = 0x44;
                esp = esp.wrapping_add(0x44);
                fl_a = esp; fl_b = addo;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xC);
                edx = self.m.r32(esi.wrapping_add(0x4BC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FA0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56FA0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56F860, 0x56FA0B);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x56FA0E;
                continue;
            }
            0x56FA0E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56fa20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56fa20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56FA20, 0);
        let mut pc = 0x56FA20u32;
        loop {
            match pc {
            0x56FA20 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x4B8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FA38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56FA38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FA20, 0x56FA38);
                ecx = self.m.r32(esi.wrapping_add(0x4B8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FA4D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56FA4D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FA20, 0x56FA4D);
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esi.wrapping_add(0x4B8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FA60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56FA60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FA20, 0x56FA60);
                edx = self.m.r32(esi.wrapping_add(0x4B8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x3C);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FA75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56FA75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FA20, 0x56FA75);
                ecx = self.m.r32(esp.wrapping_add(0x44));
                edx = self.m.r32(esi.wrapping_add(0x4B8));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FA88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d38a4(&mut r) { self.gen_bt.push(0x56FA88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FA20, 0x56FA88);
                let addo = 0x44;
                esp = esp.wrapping_add(0x44);
                fl_a = esp; fl_b = addo;
                { let v = 0x1000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x4E4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FA9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x56FA9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FA20, 0x56FA9D);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esi.wrapping_add(0x14E4), (edi));
                self.m.w32(esi.wrapping_add(0x494), (edi));
                self.m.w32(esi.wrapping_add(0x498), (edi));
                self.m.w8(esi.wrapping_add(0x490), (1) as u8);
                self.m.w32(ecx.wrapping_add(0x7EF0), (edi));
                self.m.w32(esi.wrapping_add(0x4AC), (edi));
                self.m.w32(esi.wrapping_add(0x4B0), (0xFFFFFFFF));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x18), (edi));
                self.m.w32(eax.wrapping_add(0x14), (edi));
                self.m.w32(eax.wrapping_add(0x10), (edi));
                self.m.w32(eax.wrapping_add(0xC), (edi));
                self.m.w32(eax.wrapping_add(8), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x56faf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_56faf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x56FAF0, 0);
        let mut pc = 0x56FAF0u32;
        loop {
            match pc {
            0x56FAF0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61352B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x438;
                esp = esp.wrapping_sub(0x438);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                eax = (eax & !0xFF) | (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x4B8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                self.m.w32(esp.wrapping_add(0x30), (esi));
                if (fl_a as u8 as i8) <= (fl_b as u8 as i8) { pc = 0x56FB8D; continue; }
                pc = 0x56FB2E;
                continue;
            }
            0x56FB2E => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a != fl_b { pc = 0x57035C; continue; }
                pc = 0x56FB36;
                continue;
            }
            0x56FB36 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = 0xC;
                self.m.w32(esp.wrapping_add(0x38), (7));
                self.m.w32(esp.wrapping_add(0x3C), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FB53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x56FB53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FB53);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57035C; continue; }
                pc = 0x56FB5B;
                continue;
            }
            0x56FB5B => {
                self.m.w32(eax, (0x16));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(eax.wrapping_add(4), (ecx));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(eax.wrapping_add(8), (edx));
                self.m.w8(ebx.wrapping_add(0x490), (3) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x444));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56FB8D => {
                ecx = 1;
                fl_a = self.m.r32(ebx.wrapping_add(0x49C)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x56FD67; continue; }
                pc = 0x56FB9E;
                continue;
            }
            0x56FB9E => {
                edi = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esp.wrapping_add(0x18), (0));
                pc = 0x56FBB0;
                continue;
            }
            0x56FBB0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x30);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FBBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56FBBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FBBF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x56FD17; continue; }
                pc = 0x56FBCB;
                continue;
            }
            0x56FBCB => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = 0x1000;
                if fl_a > fl_b { pc = 0x56FD17; continue; }
                pc = 0x56FBDB;
                continue;
            }
            0x56FBDB => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(0x4E4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FBEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56FBEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FBEB);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x56FD17; continue; }
                pc = 0x56FBF7;
                continue;
            }
            0x56FBF7 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if fl_a == 0 { pc = 0x56FBB0; continue; }
                pc = 0x56FC05;
                continue;
            }
            0x56FC05 => {
                pc = 0x56FC14;
                continue;
            }
            0x56FC10 => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x56FC14;
                continue;
            }
            0x56FC14 => {
                ecx = self.m.r32(ebx.wrapping_add(0x49C));
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0xD778));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x2C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4E4);
                esi = esp.wrapping_add(0x4C);
                eax = esp.wrapping_add(0x38);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FC49);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564ea0(&mut r) { self.gen_bt.push(0x56FC49); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FC49);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                if (fl_a as i32) <= 0 { pc = 0x56FD03; continue; }
                pc = 0x56FC55;
                continue;
            }
            0x56FC55 => {
                esi = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(edi.wrapping_add(8));
                eax = self.m.r32(edi.wrapping_add(0xC));
                let addo = 3;
                esi = esi.wrapping_add(3);
                fl_a = esi; fl_b = addo;
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(0xF);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56FC7C; continue; }
                pc = 0x56FC6F;
                continue;
            }
            0x56FC6F => {
                ebx = edx.wrapping_add(ecx.wrapping_mul(1));
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56FCFF; continue; }
                pc = 0x56FC7A;
                continue;
            }
            0x56FC7A => {
                pc = 0x56FC8B;
                continue;
            }
            0x56FC7C => {
                eax = edx.wrapping_add(ecx.wrapping_mul(1));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56FC8B; continue; }
                pc = 0x56FC84;
                continue;
            }
            0x56FC84 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0xC));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x56FD03; continue; }
                pc = 0x56FC8B;
                continue;
            }
            0x56FC8B => {
                eax = self.m.r32(edi);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ebx = esi.wrapping_add(4);
                self.m.w32(eax, (ebx));
                self.m.w32(eax.wrapping_add(4), (0));
                ebx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x56FCA5; continue; }
                pc = 0x56FCA2;
                continue;
            }
            0x56FCA2 => {
                self.m.w32(ebx.wrapping_add(4), (eax));
                pc = 0x56FCA5;
                continue;
            }
            0x56FCA5 => {
                fl_a = self.m.r32(edi.wrapping_add(0x14)); fl_b = 0;
                self.m.w32(edi.wrapping_add(0x10), (eax));
                if fl_a != fl_b { pc = 0x56FCB1; continue; }
                pc = 0x56FCAE;
                continue;
            }
            0x56FCAE => {
                self.m.w32(edi.wrapping_add(0x14), (eax));
                pc = 0x56FCB1;
                continue;
            }
            0x56FCB1 => {
                let addo = 1;
                { let v = (self.m.r32(edi.wrapping_add(0x18)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0x18), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x18)); fl_b = addo;
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                let addo = 8;
                eax = eax.wrapping_add(8);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_add(8), (edx));
                if fl_a == 0 { pc = 0x56FCFF; continue; }
                pc = 0x56FCBF;
                continue;
            }
            0x56FCBF => {
                fl_a = esi & esi; fl_b = 0;
                ebx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(eax, (ebx));
                if fl_a == 0 { pc = 0x56FCDB; continue; }
                pc = 0x56FCC9;
                continue;
            }
            0x56FCC9 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FCD8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x56FCD8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FCD8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x56FCDB;
                continue;
            }
            0x56FCDB => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edx; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx; fl_b = 2;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (edx));
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = edx; fl_b = eax;
                if fl_a < fl_b { pc = 0x56FC10; continue; }
                pc = 0x56FCFF;
                continue;
            }
            0x56FCFF => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x56FD03;
                continue;
            }
            0x56FD03 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x57035C; continue; }
                pc = 0x56FD0E;
                continue;
            }
            0x56FD0E => {
                esi = self.m.r32(esp.wrapping_add(0x30));
                pc = 0x56FBB0;
                continue;
            }
            0x56FD17 => {
                ecx = esp.wrapping_add(0x38);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                eax = edi;
                self.m.w8(ebx.wrapping_add(0x490), (2) as u8);
                self.m.w32(esp.wrapping_add(0x40), (7));
                self.m.w32(esp.wrapping_add(0x44), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FD41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x56FD41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FD41);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57035C; continue; }
                pc = 0x56FD49;
                continue;
            }
            0x56FD49 => {
                self.m.w8(ebx.wrapping_add(0x490), (3) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x444));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56FD67 => {
                edi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56FD7A; continue; }
                pc = 0x56FD6E;
                continue;
            }
            0x56FD6E => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x7EF0)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0x7EF0), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7EF0)); fl_b = addo;
                pc = 0x56FD7A;
                continue;
            }
            0x56FD7A => {
                eax = self.m.r32(ebx.wrapping_add(0x14E4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x1000;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4E4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FD97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4531(&mut r) { self.gen_bt.push(0x56FD97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FD97);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if fl_a != 0 { pc = 0x56FE9E; continue; }
                pc = 0x56FDA6;
                continue;
            }
            0x56FDA6 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x14E4)); fl_b = eax;
                if fl_a != fl_b { pc = 0x56FE9E; continue; }
                pc = 0x56FDB2;
                continue;
            }
            0x56FDB2 => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x5CC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x56FDE7; continue; }
                pc = 0x56FDC1;
                continue;
            }
            0x56FDC1 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB0A)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x56FDE7; continue; }
                pc = 0x56FDCD;
                continue;
            }
            0x56FDCD => {
                edx = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(edx.wrapping_add(0x18)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x57035C; continue; }
                pc = 0x56FDDA;
                continue;
            }
            0x56FDDA => {
                fl_a = self.m.r32(eax.wrapping_add(0x7258)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57035C; continue; }
                pc = 0x56FDE7;
                continue;
            }
            0x56FDE7 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x56FE4D; continue; }
                pc = 0x56FDEB;
                continue;
            }
            0x56FDEB => {
                edi = self.m.r32(eax.wrapping_add(0x726C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a <= fl_b { pc = 0x56FE4D; continue; }
                pc = 0x56FDFB;
                continue;
            }
            0x56FDFB => {
                pc = 0x56FE00;
                continue;
            }
            0x56FE00 => {
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(4)));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x56FE3A; continue; }
                pc = 0x56FE0A;
                continue;
            }
            0x56FE0A => {
                fl_a = self.m.r32(ecx.wrapping_add(0x18)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56FE3A; continue; }
                pc = 0x56FE10;
                continue;
            }
            0x56FE10 => {
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x57035C; continue; }
                pc = 0x56FE18;
                continue;
            }
            0x56FE18 => {
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x28);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FE2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5410b0(&mut r) { self.gen_bt.push(0x56FE2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FE2B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x56FE3A; continue; }
                pc = 0x56FE2F;
                continue;
            }
            0x56FE2F => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0xF;
                if fl_a == fl_b { pc = 0x57035C; continue; }
                pc = 0x56FE3A;
                continue;
            }
            0x56FE3A => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r8(edx) as u32);
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56FE00; continue; }
                pc = 0x56FE4D;
                continue;
            }
            0x56FE4D => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = esp.wrapping_add(0x38);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                self.m.w8(ebx.wrapping_add(0x490), (2) as u8);
                self.m.w32(esp.wrapping_add(0x40), (7));
                self.m.w32(esp.wrapping_add(0x44), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FE78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x56FE78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FE78);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57035C; continue; }
                pc = 0x56FE80;
                continue;
            }
            0x56FE80 => {
                self.m.w8(ebx.wrapping_add(0x490), (3) as u8);
                ecx = self.m.r32(esp.wrapping_add(0x444));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x56FE9E => {
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x14E4)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x14E4), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x14E4)); fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x14E4));
                fl_a = eax; fl_b = 0x1000;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                if fl_a < fl_b { pc = 0x56FEBD; continue; }
                pc = 0x56FEB5;
                continue;
            }
            0x56FEB5 => {
                self.m.w32(esp.wrapping_add(0x28), (0x800));
                pc = 0x56FEBD;
                continue;
            }
            0x56FEBD => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x17), (0) as u8);
                self.m.w8(esp.wrapping_add(0x16), (0) as u8);
                self.m.w8(esp.wrapping_add(0x15), (0) as u8);
                self.m.w32(esp.wrapping_add(0x10), (0));
                if fl_a <= fl_b { pc = 0x57030E; continue; }
                pc = 0x56FEDF;
                continue;
            }
            0x56FEDF => {
                pc = 0x56FEE0;
                continue;
            }
            0x56FEE0 => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x56FEF9; continue; }
                pc = 0x56FEF2;
                continue;
            }
            0x56FEF2 => {
                ecx = 0xFFFFFFFE;
                pc = 0x56FF08;
                continue;
            }
            0x56FEF9 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0A)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(3);
                pc = 0x56FF08;
                continue;
            }
            0x56FF08 => {
                edx = self.m.r32(eax.wrapping_add(0xD778));
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x49C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x14E4));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                ecx = ebx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x4E4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esp.wrapping_add(0x4C);
                eax = esp.wrapping_add(0x30);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FF3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_564ea0(&mut r) { self.gen_bt.push(0x56FF3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FF3D);
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                if fl_a == 0 { pc = 0x570233; continue; }
                pc = 0x56FF4B;
                continue;
            }
            0x56FF4B => {
                if (fl_a as i32) < 0 { pc = 0x570271; continue; }
                pc = 0x56FF51;
                continue;
            }
            0x56FF51 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x49C)); fl_b = 0xC;
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56FF75; continue; }
                pc = 0x56FF5E;
                continue;
            }
            0x56FF5E => {
                fl_a = ecx; fl_b = 0xC;
                if fl_a != fl_b { pc = 0x56FF75; continue; }
                pc = 0x56FF63;
                continue;
            }
            0x56FF63 => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FF6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_540130(&mut r) { self.gen_bt.push(0x56FF6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FF6F);
                ecx = eax;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x56FF75;
                continue;
            }
            0x56FF75 => {
                fl_a = ecx; fl_b = 0x6C;
                esi = 2;
                if fl_a == fl_b { pc = 0x56FF81; continue; }
                pc = 0x56FF7F;
                continue;
            }
            0x56FF7F => {
                esi = ecx;
                pc = 0x56FF81;
                continue;
            }
            0x56FF81 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5700FF; continue; }
                pc = 0x56FF8C;
                continue;
            }
            0x56FF8C => {
                fl_a = esi; fl_b = 0x68;
                if fl_a != fl_b { pc = 0x570041; continue; }
                pc = 0x56FF95;
                continue;
            }
            0x56FF95 => {
                eax = self.m.r32(ebx.wrapping_add(0x4AC));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x57030E; continue; }
                pc = 0x56FFA5;
                continue;
            }
            0x56FFA5 => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a != fl_b { pc = 0x570015; continue; }
                pc = 0x56FFB7;
                continue;
            }
            0x56FFB7 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x24), (edi));
                if fl_a <= fl_b { pc = 0x570015; continue; }
                pc = 0x56FFC2;
                continue;
            }
            0x56FFC2 => {
                edx = ecx;
                eax = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(eax) as u32);
                let addo = 0x7DBC;
                ecx = ecx.wrapping_add(0x7DBC);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                pc = 0x56FFD8;
                continue;
            }
            0x56FFD8 => {
                eax = self.m.r32(ebp.wrapping_add(0x10));
                esi = self.m.r32(eax.wrapping_add(edi.wrapping_mul(4)));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x56FFF6; continue; }
                pc = 0x56FFE2;
                continue;
            }
            0x56FFE2 => {
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x56FFF6; continue; }
                pc = 0x56FFE7;
                continue;
            }
            0x56FFE7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x56FFEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9300(&mut r) { self.gen_bt.push(0x56FFEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x56FFEC);
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x56FFF6; continue; }
                pc = 0x56FFF2;
                continue;
            }
            0x56FFF2 => {
                self.m.w32(esp.wrapping_add(0x24), (eax));
                pc = 0x56FFF6;
                continue;
            }
            0x56FFF6 => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x30));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x56FFD8; continue; }
                pc = 0x57000A;
                continue;
            }
            0x57000A => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0x32;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x57029A; continue; }
                pc = 0x570015;
                continue;
            }
            0x570015 => {
                eax = self.m.r32(ebx.wrapping_add(0x4AC));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x3C)));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                edi = self.m.r32(esp.wrapping_add(0x18));
                let addo = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(edi)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                self.m.w8(esp.wrapping_add(0x15), (1) as u8);
                self.m.w32(ebx.wrapping_add(0x4B0), (ecx));
                self.m.w32(ebx.wrapping_add(0x4AC), (eax));
                pc = 0x570220;
                continue;
            }
            0x570041 => {
                fl_a = esi; fl_b = 0x67;
                if fl_a != fl_b { pc = 0x570076; continue; }
                pc = 0x570046;
                continue;
            }
            0x570046 => {
                eax = self.m.r32(ebx.wrapping_add(0x48C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5700F6; continue; }
                pc = 0x570054;
                continue;
            }
            0x570054 => {
                ecx = self.m.r32(ebx.wrapping_add(0x4B0));
                edx = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(4)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x44);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x48));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57006D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5432e0(&mut r) { self.gen_bt.push(0x57006D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x57006D);
                let addo = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(edi)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x570220;
                continue;
            }
            0x570076 => {
                eax = self.m.r32(ebx.wrapping_add(0x4B0));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x57008A; continue; }
                pc = 0x570080;
                continue;
            }
            0x570080 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5700E4;
                continue;
            }
            0x57008A => {
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4))); fl_b = 0;
                if fl_a != fl_b { pc = 0x5700D6; continue; }
                pc = 0x570090;
                continue;
            }
            0x570090 => {
                edi = 0x1C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57009A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x57009A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x57009A);
                esi = eax;
                self.m.w32(esp.wrapping_add(0x34), (esi));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = eax;
                self.m.w32(esp.wrapping_add(0x44C), (eax));
                if fl_a == fl_b { pc = 0x5700B7; continue; }
                pc = 0x5700AD;
                continue;
            }
            0x5700AD => {
                eax = 0x4000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5700B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541060(&mut r) { self.gen_bt.push(0x5700B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x5700B7);
                pc = 0x5700B7;
                continue;
            }
            0x5700B7 => {
                edx = self.m.r32(ebp.wrapping_add(0x10));
                edi = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x44C), (0xFFFFFFFF));
                ecx = self.m.r32(ebx.wrapping_add(0x4B0));
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(4)), (eax));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                pc = 0x5700D6;
                continue;
            }
            0x5700D6 => {
                eax = esp.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x4B0));
                eax = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4)));
                pc = 0x5700E4;
                continue;
            }
            0x5700E4 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5700EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x5700EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x5700EE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57030E; continue; }
                pc = 0x5700F6;
                continue;
            }
            0x5700F6 => {
                let addo = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(edi)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x570220;
                continue;
            }
            0x5700FF => {
                edi = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edi; fl_b = 1;
                if fl_a != fl_b { pc = 0x57013A; continue; }
                pc = 0x570107;
                continue;
            }
            0x570107 => {
                edx = self.m.r32(ebx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57016B; continue; }
                pc = 0x570119;
                continue;
            }
            0x570119 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x17)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5702A8; continue; }
                pc = 0x570124;
                continue;
            }
            0x570124 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x57016B; continue; }
                pc = 0x570128;
                continue;
            }
            0x570128 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                self.m.w8(esp.wrapping_add(0x17), (1) as u8);
                pc = 0x570220;
                continue;
            }
            0x57013A => {
                fl_a = edi; fl_b = 2;
                if fl_a != fl_b { pc = 0x57016B; continue; }
                pc = 0x57013F;
                continue;
            }
            0x57013F => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57016B; continue; }
                pc = 0x570151;
                continue;
            }
            0x570151 => {
                fl_a = esi; fl_b = 8;
                if fl_a != fl_b { pc = 0x57016B; continue; }
                pc = 0x570156;
                continue;
            }
            0x570156 => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x5CC));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x57030E; continue; }
                pc = 0x570166;
                continue;
            }
            0x570166 => {
                pc = 0x5701F0;
                continue;
            }
            0x57016B => {
                fl_a = esi; fl_b = 0x67;
                if fl_a != fl_b { pc = 0x570198; continue; }
                pc = 0x570170;
                continue;
            }
            0x570170 => {
                eax = self.m.r32(ebx.wrapping_add(0x48C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57018B; continue; }
                pc = 0x57017A;
                continue;
            }
            0x57017A => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x44);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x48));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57018B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5432e0(&mut r) { self.gen_bt.push(0x57018B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x57018B);
                pc = 0x57018B;
                continue;
            }
            0x57018B => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                let addo = edx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(edx)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x570220;
                continue;
            }
            0x570198 => {
                fl_a = edi; fl_b = 2;
                if fl_a != fl_b { pc = 0x5701F0; continue; }
                pc = 0x57019D;
                continue;
            }
            0x57019D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5701F0; continue; }
                pc = 0x5701A1;
                continue;
            }
            0x5701A1 => {
                fl_a = esi; fl_b = 6;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701A6;
                continue;
            }
            0x5701A6 => {
                fl_a = esi; fl_b = 8;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701AB;
                continue;
            }
            0x5701AB => {
                fl_a = esi; fl_b = 9;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701B0;
                continue;
            }
            0x5701B0 => {
                fl_a = esi; fl_b = 0xA;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701B5;
                continue;
            }
            0x5701B5 => {
                fl_a = esi; fl_b = 0xD;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701BA;
                continue;
            }
            0x5701BA => {
                fl_a = esi; fl_b = 0xF;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701BF;
                continue;
            }
            0x5701BF => {
                fl_a = esi; fl_b = 0x63;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701C4;
                continue;
            }
            0x5701C4 => {
                fl_a = esi; fl_b = 0x66;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701C9;
                continue;
            }
            0x5701C9 => {
                fl_a = esi; fl_b = 0x6B;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701CE;
                continue;
            }
            0x5701CE => {
                fl_a = esi; fl_b = 0x6D;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701D3;
                continue;
            }
            0x5701D3 => {
                fl_a = esi; fl_b = 0x6F;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701D8;
                continue;
            }
            0x5701D8 => {
                fl_a = esi; fl_b = 0x6E;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701DD;
                continue;
            }
            0x5701DD => {
                fl_a = esi; fl_b = 0x74;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701E2;
                continue;
            }
            0x5701E2 => {
                fl_a = esi; fl_b = 0x70;
                if fl_a == fl_b { pc = 0x5701F0; continue; }
                pc = 0x5701E7;
                continue;
            }
            0x5701E7 => {
                fl_a = esi; fl_b = 0x77;
                if fl_a != fl_b { pc = 0x57030E; continue; }
                pc = 0x5701F0;
                continue;
            }
            0x5701F0 => {
                eax = esp.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570202);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x570202); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x570202);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57030E; continue; }
                pc = 0x57020A;
                continue;
            }
            0x57020A => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                fl_a = edi; fl_b = 1;
                if fl_a != fl_b { pc = 0x570220; continue; }
                pc = 0x570217;
                continue;
            }
            0x570217 => {
                fl_a = esi; fl_b = 2;
                if fl_a == fl_b { pc = 0x57030E; continue; }
                pc = 0x570220;
                continue;
            }
            0x570220 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x28));
                if fl_a < fl_b { pc = 0x56FEE0; continue; }
                pc = 0x57022E;
                continue;
            }
            0x57022E => {
                pc = 0x57030E;
                continue;
            }
            0x570233 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = 0xC;
                self.m.w32(esp.wrapping_add(0x38), (9));
                self.m.w32(esp.wrapping_add(0x3C), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570250);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x570250); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x570250);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x57030E; continue; }
                pc = 0x570258;
                continue;
            }
            0x570258 => {
                self.m.w32(eax, (0x16));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(eax.wrapping_add(4), (ecx));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(eax.wrapping_add(8), (edx));
                pc = 0x57030E;
                continue;
            }
            0x570271 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x57030E; continue; }
                pc = 0x57027C;
                continue;
            }
            0x57027C => {
                eax = esp.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x3C), (9));
                self.m.w32(esp.wrapping_add(0x40), (0));
                { let v = 0x16; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                pc = 0x570306;
                continue;
            }
            0x57029A => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x15)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57030E; continue; }
                pc = 0x5702A1;
                continue;
            }
            0x5702A1 => {
                self.m.w8(esp.wrapping_add(0x16), (1) as u8);
                pc = 0x57030E;
                continue;
            }
            0x5702A8 => {
                edi = self.m.r32(esp.wrapping_add(0x38));
                ecx = edx;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x5CC));
                edi = edi.wrapping_sub(self.m.r32(ecx.wrapping_add(0x5CC)));
                fl_a = edi; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5702C7; continue; }
                pc = 0x5702B9;
                continue;
            }
            0x5702B9 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5702C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x5702C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x5702C7);
                pc = 0x5702C7;
                continue;
            }
            0x5702C7 => {
                fl_a = esi; fl_b = 8;
                if fl_a != fl_b { pc = 0x5702EF; continue; }
                pc = 0x5702CC;
                continue;
            }
            0x5702CC => {
                fl_a = edi; fl_b = 1;
                if fl_a > fl_b { pc = 0x5702EF; continue; }
                pc = 0x5702D1;
                continue;
            }
            0x5702D1 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5702E7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x5702E7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x5702E7);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x10)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x10), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = addo;
                pc = 0x5702EF;
                continue;
            }
            0x5702EF => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x570300; continue; }
                pc = 0x5702F3;
                continue;
            }
            0x5702F3 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570300);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x570300); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x570300);
                pc = 0x570300;
                continue;
            }
            0x570300 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x570306;
                continue;
            }
            0x570306 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x57030E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x57030E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x57030E);
                pc = 0x57030E;
                continue;
            }
            0x57030E => {
                eax = self.m.r32(ebx.wrapping_add(0x14E4));
                esi = self.m.r32(esp.wrapping_add(0x10));
                fl_a = esi; fl_b = eax;
                if fl_a >= fl_b { pc = 0x57033E; continue; }
                pc = 0x57031C;
                continue;
            }
            0x57031C => {
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x4E4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx.wrapping_add(0x4E4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x570333);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3f30(&mut r) { self.gen_bt.push(0x570333); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x56FAF0, 0x570333);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x14E4)); fl_b = esi;
                { let v = (self.m.r32(ebx.wrapping_add(0x14E4)).wrapping_sub(esi)); self.m.w32(ebx.wrapping_add(0x14E4), v); }
                pc = 0x570348;
                continue;
            }
            0x57033E => {
                self.m.w32(ebx.wrapping_add(0x14E4), (0));
                pc = 0x570348;
                continue;
            }
            0x570348 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x57035C; continue; }
                pc = 0x57034E;
                continue;
            }
            0x57034E => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x16)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x57035C; continue; }
                pc = 0x570355;
                continue;
            }
            0x570355 => {
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x4AC)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x4AC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x4AC)); fl_b = addo;
                pc = 0x57035C;
                continue;
            }
            0x57035C => {
                ecx = self.m.r32(esp.wrapping_add(0x444));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x56dea0: the hand-written shim `sh_wall_time`, below the caller's stack (it may enter
    /// transliterated code again)
    pub(in crate::wa) fn f_56dea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let sp_save = self.gen_sp;
        self.gen_sp = r.esp;
        let res = self.sh_wall_time(r);
        self.gen_sp = sp_save;
        res
    }

}
