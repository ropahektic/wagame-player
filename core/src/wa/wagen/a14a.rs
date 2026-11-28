//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x528480 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_528480(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x528480, 0);
        let mut pc = 0x528480u32;
        loop {
            match pc {
            0x528480 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD94B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5284D7; continue; }
                pc = 0x528495;
                continue;
            }
            0x528495 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x7340));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x734C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax.wrapping_add(0x730C));
                eax = self.m.r32(eax.wrapping_add(0x7318));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5284C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5284C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528480, 0x5284C4);
                eax = self.m.r32(esi.wrapping_add(0x488));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax.wrapping_add(0x777C), (1));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5284D7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52850E; continue; }
                pc = 0x5284E0;
                continue;
            }
            0x5284E0 => {
                esi = self.m.r32(eax.wrapping_add(0x7340));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x734C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(eax.wrapping_add(0x730C));
                eax = self.m.r32(eax.wrapping_add(0x7318));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52850E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52850E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528480, 0x52850E);
                pc = 0x52850E;
                continue;
            }
            0x52850E => {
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

    /// WA 0x528510 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_528510(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x528510, 0);
        let mut pc = 0x528510u32;
        loop {
            match pc {
            0x528510 => {
                eax = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r16(eax.wrapping_add(0xD78A)) as u32);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_mul(0x32);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = (self.m.r16(eax.wrapping_add(0xD788)) as u32);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi.wrapping_mul(0x32);
                edi = 0xD;
                eax = ecx.wrapping_add(0x128);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebp = edi.wrapping_sub(0xC);
                pc = 0x528541;
                continue;
            }
            0x528541 => {
                self.m.w32(eax.wrapping_sub(0x34), (ebx));
                self.m.w32(eax, (ebx));
                self.m.w32(eax.wrapping_add(0x34), (esi));
                self.m.w32(eax.wrapping_add(0x9C), (edx));
                self.m.w32(eax.wrapping_add(0xD0), (edx));
                self.m.w32(eax.wrapping_add(0x68), (ebx));
                self.m.w32(eax.wrapping_add(0x18C), (ebp));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x528541; continue; }
                pc = 0x528565;
                continue;
            }
            0x528565 => {
                edx = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                edx = (((self.m.r8(eax.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x128), (ebp));
                eax = self.m.r32(ecx.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                edx = self.m.r32(ecx.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x5285E4; continue; }
                pc = 0x528598;
                continue;
            }
            0x528598 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x5285CB; continue; }
                pc = 0x52859C;
                continue;
            }
            0x52859C => {
                edx = ecx.wrapping_add(0x22C);
                pc = 0x5285B0;
                continue;
            }
            0x5285B0 => {
                self.m.w32(edx, (0xFFFFFFFF));
                esi = self.m.r32(ecx.wrapping_add(0x488));
                esi = self.m.r32(esi.wrapping_add(0x24));
                esi = (self.m.r8(esi) as u32);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5285B0; continue; }
                pc = 0x5285CB;
                continue;
            }
            0x5285CB => {
                eax = self.m.r32(ecx.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = (((self.m.r8(edx.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x22C), (ebp));
                pc = 0x52864F;
                continue;
            }
            0x5285E4 => {
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52860B; continue; }
                pc = 0x5285E8;
                continue;
            }
            0x5285E8 => {
                edx = ecx.wrapping_add(0x22C);
                pc = 0x5285F0;
                continue;
            }
            0x5285F0 => {
                self.m.w32(edx, (0xFFFFFFFE));
                esi = self.m.r32(ecx.wrapping_add(0x488));
                esi = self.m.r32(esi.wrapping_add(0x24));
                esi = (self.m.r8(esi) as u32);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5285F0; continue; }
                pc = 0x52860B;
                continue;
            }
            0x52860B => {
                eax = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52864F; continue; }
                pc = 0x52861E;
                continue;
            }
            0x52861E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x528620;
                continue;
            }
            0x528620 => {
                eax = (((self.m.r8(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x450)) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528633; continue; }
                pc = 0x52862C;
                continue;
            }
            0x52862C => {
                self.m.w32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x22C), (ebx));
                pc = 0x528633;
                continue;
            }
            0x528633 => {
                eax = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                edi = (self.m.r8(eax.wrapping_add(0x44C)) as u32);
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                let addo = 0xBB8;
                esi = esi.wrapping_add(0xBB8);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528620; continue; }
                pc = 0x52864F;
                continue;
            }
            0x52864F => {
                eax = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52868B; continue; }
                pc = 0x52865E;
                continue;
            }
            0x52865E => {
                esi = ecx.wrapping_add(0x54);
                pc = 0x528661;
                continue;
            }
            0x528661 => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x528676; continue; }
                pc = 0x528667;
                continue;
            }
            0x528667 => {
                self.m.w32(eax.wrapping_add(0x18), (ebx));
                self.m.w32(eax.wrapping_add(0x14), (ebx));
                self.m.w32(eax.wrapping_add(0x10), (ebx));
                self.m.w32(eax.wrapping_add(0xC), (ebx));
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x528676;
                continue;
            }
            0x528676 => {
                eax = self.m.r32(ecx.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                eax = (self.m.r8(eax) as u32);
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528661; continue; }
                pc = 0x52868B;
                continue;
            }
            0x52868B => {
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

    /// WA 0x528690 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_528690(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x528690, 0);
        let mut pc = 0x528690u32;
        loop {
            match pc {
            0x528690 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x458), (eax));
                self.m.w32(esi.wrapping_add(0x450), (ebx));
                self.m.w32(esi.wrapping_add(0x454), (ebx));
                self.m.w32(ecx.wrapping_add(0x72E0), (eax));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x72E4), (eax));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x72E8), (ebx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5286E0;
                continue;
            }
            0x5286E0 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x73B0), (ebx));
                let addo = 0x14;
                eax = eax.wrapping_add(0x14);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x118;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5286E0; continue; }
                pc = 0x5286F7;
                continue;
            }
            0x5286F7 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x739C), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x72F4), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x72F8), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x72FC), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7300), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7304), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = self.m.r32(edx.wrapping_add(0xD774));
                self.m.w32(eax.wrapping_add(0x72EC), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x72EC));
                self.m.w32(eax.wrapping_add(0x72F0), (edx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7378), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7374), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x737C), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x77DC), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x77E0), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7784), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0xF362)) as u32);
                self.m.w32(eax.wrapping_add(0x7788), (edx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x778C), (0x10000));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7790), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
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
                self.m.w32(ecx.wrapping_add(0x7380), (eax));
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x7380));
                self.m.w32(eax.wrapping_add(0x7388), (edx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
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
                self.m.w32(ecx.wrapping_add(0x7384), (eax));
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x7384));
                self.m.w32(eax.wrapping_add(0x738C), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7D84), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7E4C), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x77D4), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x77D8), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x5288E2; continue; }
                pc = 0x528877;
                continue;
            }
            0x528877 => {
                ecx = 0x7D88;
                pc = 0x528880;
                continue;
            }
            0x528880 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(edx.wrapping_mul(1)), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DBC), (1) as u8);
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DC9), (1) as u8);
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DD6), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DE3), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7DF0), ((ebx & 0xFF)) as u8);
                edx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(edx) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528880; continue; }
                pc = 0x5288E2;
                continue;
            }
            0x5288E2 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(eax.wrapping_add(0x7E03), ((ebx & 0xFF)) as u8);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ecx.wrapping_add(0x7E04), ((ebx & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528900);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_524700(&mut r) { self.gen_bt.push(0x528900); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528690, 0x528900);
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(edx.wrapping_add(0x7E41), ((ebx & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7E50), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E54), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7E58), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7E5C), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E60), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7E64), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7E68), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E6C), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7E88), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7E8C), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E90), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7E94), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x7E98), (ebx));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7EA0), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x7EA4), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x8148), (1));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x8158), (ebx));
                self.m.w32(eax.wrapping_add(0x815C), (ebx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(eax.wrapping_add(0x8160), (ebx));
                self.m.w32(eax.wrapping_add(0x8164), (ebx));
                esi = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(esi.wrapping_add(0x24));
                ecx = self.m.r32(esi.wrapping_add(0x20));
                eax = (self.m.r8(eax.wrapping_add(0xD94C)) as u32);
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528A0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528A0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528690, 0x528A0F);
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

    /// WA 0x528a20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_528a20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x528A20, 0);
        let mut pc = 0x528A20u32;
        loop {
            match pc {
            0x528A20 => {
                eax = self.m.r32(ecx.wrapping_add(0x484));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x528a30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_528a30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x528A30, 0);
        let mut pc = 0x528A30u32;
        loop {
            match pc {
            0x528A30 => {
                fl_a = esp; fl_b = 0x398;
                esp = esp.wrapping_sub(0x398);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528A54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528A54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528A30, 0x528A54);
                ebp = self.m.r32(esp.wrapping_add(0x3A8));
                { let v = 0x1900; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528A68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x528A68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528A30, 0x528A68);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x4628;
                ecx = ecx.wrapping_add(0x4628);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528A7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522730(&mut r) { self.gen_bt.push(0x528A7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528A30, 0x528A7E);
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x7E8C));
                self.m.w32(ebp.wrapping_add(0x18F4), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x7E90));
                self.m.w32(ebp.wrapping_add(0x18F8), (edx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x7E94));
                self.m.w32(ebp.wrapping_add(0x18FC), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x474));
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x528AD4; continue; }
                pc = 0x528ABF;
                continue;
            }
            0x528ABF => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x4624));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x528AD4; continue; }
                pc = 0x528ACF;
                continue;
            }
            0x528ACF => {
                self.m.w32(ebp, (ecx));
                pc = 0x528AD7;
                continue;
            }
            0x528AD4 => {
                self.m.w32(ebp, (eax));
                pc = 0x528AD7;
                continue;
            }
            0x528AD7 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x5D4));
                self.m.w32(ebp.wrapping_add(4), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x5D8));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(ebp.wrapping_add(8), (eax));
                self.m.w32(ebp.wrapping_add(0xC), (ecx));
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x7E3D)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(0x10), ((eax & 0xFF)) as u8);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = (self.m.r8(ecx.wrapping_add(0x7E3E)) as u32);
                self.m.w32(ebp.wrapping_add(0x14), (edx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x528B84; continue; }
                pc = 0x528B27;
                continue;
            }
            0x528B27 => {
                ecx = eax;
                edx = self.m.r32(ecx.wrapping_add(0x1C));
                eax = self.m.r32(edx.wrapping_add(8));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (eax));
                if (fl_a as i32) <= 0 { pc = 0x528B7C; continue; }
                pc = 0x528B39;
                continue;
            }
            0x528B39 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ebp.wrapping_add(0x18BC);
                pc = 0x528B40;
                continue;
            }
            0x528B40 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x1C));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528B51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528B51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528A30, 0x528B51);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x528B64; continue; }
                pc = 0x528B55;
                continue;
            }
            0x528B55 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = (((self.m.r8(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7DE3)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x528B69; continue; }
                pc = 0x528B64;
                continue;
            }
            0x528B64 => {
                eax = 1;
                pc = 0x528B69;
                continue;
            }
            0x528B69 => {
                self.m.w32(ebx, (eax));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x10));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528B40; continue; }
                pc = 0x528B77;
                continue;
            }
            0x528B77 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x528B7C;
                continue;
            }
            0x528B7C => {
                self.m.w32(ebp.wrapping_add(0x18F0), (eax));
                pc = 0x528BBE;
                continue;
            }
            0x528B84 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x528BB8; continue; }
                pc = 0x528B8D;
                continue;
            }
            0x528B8D => {
                edi = ebp.wrapping_add(0x18BC);
                pc = 0x528B93;
                continue;
            }
            0x528B93 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7DD6)) as u32)) & 0xFF); fl_b = (((edx & 0xFF)) & 0xFF);
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(edi.wrapping_sub(4), (edx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(edx) as u32);
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528B93; continue; }
                pc = 0x528BB8;
                continue;
            }
            0x528BB8 => {
                self.m.w32(ebp.wrapping_add(0x18F0), (ecx));
                pc = 0x528BBE;
                continue;
            }
            0x528BBE => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = (self.m.r8(eax.wrapping_add(0x764C)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xF361), ((edx & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = (self.m.r8(eax.wrapping_add(0x7788)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xF362), ((edx & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x420));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = eax.wrapping_mul(0x64);
                edx = self.m.r32(ecx.wrapping_add(0x24));
                let addo = 0xFFFF;
                eax = eax.wrapping_add(0xFFFF);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(edx.wrapping_add(0xDAA8), (eax));
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = (self.m.r8(eax.wrapping_add(0x7644)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xF363), ((edx & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = (self.m.r8(eax.wrapping_add(0x7648)) as u32);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w8(ecx.wrapping_add(0xF364), ((edx & 0xFF)) as u8);
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(esi.wrapping_add(0x414)) as u32);
                self.m.w8(ecx.wrapping_add(0xF365), ((edx & 0xFF)) as u8);
                ecx = self.m.r32(esi.wrapping_add(0x2A0));
                eax = ecx;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x2AC));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x2AC)));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w32(edx.wrapping_add(0xF368), (eax));
                ecx = self.m.r32(esi.wrapping_add(0x2A4));
                eax = ecx;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x2A8));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x2A8)));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & ecx;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                self.m.w32(edx.wrapping_add(0xF36C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x528CB1; continue; }
                pc = 0x528CA1;
                continue;
            }
            0x528CA1 => {
                esi = eax;
                ecx = self.m.r32(esi);
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x10)) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(0xF370), ((eax & 0xFF)) as u8);
                pc = 0x528CB1;
                continue;
            }
            0x528CB1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x398;
                esp = esp.wrapping_add(0x398);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x528cd0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_528cd0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x528CD0, 0);
        let mut pc = 0x528CD0u32;
        loop {
            match pc {
            0x528CD0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x438)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x438);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528CFB; continue; }
                pc = 0x528CEB;
                continue;
            }
            0x528CEB => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528CFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x528CFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528CFB);
                pc = 0x528CFB;
                continue;
            }
            0x528CFB => {
                fl_a = self.m.r32(esi.wrapping_add(0x43C)); fl_b = 0;
                edi = esi.wrapping_add(0x43C);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528D1A; continue; }
                pc = 0x528D0A;
                continue;
            }
            0x528D0A => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7718;
                eax = eax.wrapping_add(0x7718);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528D1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x528D1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528D1A);
                pc = 0x528D1A;
                continue;
            }
            0x528D1A => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F4)); fl_b = 0;
                edi = esi.wrapping_add(0x3F4);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528D39; continue; }
                pc = 0x528D29;
                continue;
            }
            0x528D29 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7718;
                eax = eax.wrapping_add(0x7718);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528D39);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x528D39); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528D39);
                pc = 0x528D39;
                continue;
            }
            0x528D39 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3F8)); fl_b = 0;
                edi = esi.wrapping_add(0x3F8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x528D58; continue; }
                pc = 0x528D48;
                continue;
            }
            0x528D48 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528D58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x528D58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528D58);
                pc = 0x528D58;
                continue;
            }
            0x528D58 => {
                fl_a = self.m.r32(esi.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x528D84; continue; }
                pc = 0x528D5E;
                continue;
            }
            0x528D5E => {
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528D68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528D68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528D68);
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528D74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528D74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528D74);
                ecx = self.m.r32(esi.wrapping_add(8));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x528D84; continue; }
                pc = 0x528D7B;
                continue;
            }
            0x528D7B => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528D84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528D84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528D84);
                pc = 0x528D84;
                continue;
            }
            0x528D84 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x528DBD; continue; }
                pc = 0x528D8D;
                continue;
            }
            0x528D8D => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                edi = self.m.r32(esi.wrapping_add(0x474));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ebx.wrapping_add(0xC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528DA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x528DA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528DA0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x528DB0; continue; }
                pc = 0x528DA4;
                continue;
            }
            0x528DA4 => {
                self.m.w32(eax, (0x16));
                self.m.w32(eax.wrapping_add(4), (edi));
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x528DB0;
                continue;
            }
            0x528DB0 => {
                ecx = self.m.r32(esi.wrapping_add(0x50));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528DBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528DBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528DBD);
                pc = 0x528DBD;
                continue;
            }
            0x528DBD => {
                edi = self.m.r32(esi.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528DDE; continue; }
                pc = 0x528DC4;
                continue;
            }
            0x528DC4 => {
                eax = self.m.r32(edi.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528DCD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528DCD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528DCD);
                ecx = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528DD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528DD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528DD5);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528DDB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528DDB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528DDB);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x528DDE;
                continue;
            }
            0x528DDE => {
                edi = self.m.r32(esi.wrapping_add(0x14));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528DF6; continue; }
                pc = 0x528DE5;
                continue;
            }
            0x528DE5 => {
                edx = self.m.r32(edi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528DED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528DED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528DED);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528DF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528DF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528DF3);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x528DF6;
                continue;
            }
            0x528DF6 => {
                edi = self.m.r32(esi.wrapping_add(0x28));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528E0E; continue; }
                pc = 0x528DFD;
                continue;
            }
            0x528DFD => {
                eax = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E05);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E0B);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x528E0E;
                continue;
            }
            0x528E0E => {
                edi = self.m.r32(esi.wrapping_add(0x40));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528E26; continue; }
                pc = 0x528E15;
                continue;
            }
            0x528E15 => {
                ecx = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E1D);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E23);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x528E26;
                continue;
            }
            0x528E26 => {
                edi = self.m.r32(esi.wrapping_add(0x48));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528E47; continue; }
                pc = 0x528E2D;
                continue;
            }
            0x528E2D => {
                edx = self.m.r32(edi.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E36);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E36); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E36);
                eax = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E3E);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E44);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x528E47;
                continue;
            }
            0x528E47 => {
                ecx = self.m.r32(esi.wrapping_add(0x4C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E50);
                edi = self.m.r32(esi.wrapping_add(0x50));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528E6B; continue; }
                pc = 0x528E5A;
                continue;
            }
            0x528E5A => {
                edx = self.m.r32(edi);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E62);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E68);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x528E6B;
                continue;
            }
            0x528E6B => {
                edi = self.m.r32(esi.wrapping_add(0x3C));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528E83; continue; }
                pc = 0x528E72;
                continue;
            }
            0x528E72 => {
                eax = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E7A);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E80);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E80); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E80);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x528E83;
                continue;
            }
            0x528E83 => {
                ebx = esi.wrapping_add(0x54);
                self.m.w32(esp.wrapping_add(0xC), (0xD));
                pc = 0x528E90;
                continue;
            }
            0x528E90 => {
                edi = self.m.r32(ebx);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528EA7; continue; }
                pc = 0x528E96;
                continue;
            }
            0x528E96 => {
                ecx = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528E9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528E9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528E9E);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528EA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528EA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528EA4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x528EA7;
                continue;
            }
            0x528EA7 => {
                let addo = 4;
                ebx = ebx.wrapping_add(4);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0xC), v); }
                if fl_a != fl_b { pc = 0x528E90; continue; }
                pc = 0x528EB1;
                continue;
            }
            0x528EB1 => {
                eax = self.m.r32(esi.wrapping_add(0x88));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x528EC4; continue; }
                pc = 0x528EBB;
                continue;
            }
            0x528EBB => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528EC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528EC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528EC1);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x528EC4;
                continue;
            }
            0x528EC4 => {
                eax = self.m.r32(esi.wrapping_add(0x8C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x528ED7; continue; }
                pc = 0x528ECE;
                continue;
            }
            0x528ECE => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528ED4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528ED4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528ED4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x528ED7;
                continue;
            }
            0x528ED7 => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x528EEA; continue; }
                pc = 0x528EE1;
                continue;
            }
            0x528EE1 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528EE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528EE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528EE7);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x528EEA;
                continue;
            }
            0x528EEA => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x528EFA; continue; }
                pc = 0x528EF1;
                continue;
            }
            0x528EF1 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528EFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528EFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528EFA);
                pc = 0x528EFA;
                continue;
            }
            0x528EFA => {
                eax = self.m.r32(esi.wrapping_add(0x30));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x528F0A; continue; }
                pc = 0x528F01;
                continue;
            }
            0x528F01 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F07);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528F07); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F07);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x528F0A;
                continue;
            }
            0x528F0A => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x528F1A; continue; }
                pc = 0x528F11;
                continue;
            }
            0x528F11 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528F1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F1A);
                pc = 0x528F1A;
                continue;
            }
            0x528F1A => {
                eax = self.m.r32(esi.wrapping_add(0x38));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x528F2A; continue; }
                pc = 0x528F21;
                continue;
            }
            0x528F21 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528F27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F27);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x528F2A;
                continue;
            }
            0x528F2A => {
                ecx = self.m.r32(esi.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x528F3A; continue; }
                pc = 0x528F31;
                continue;
            }
            0x528F31 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528F3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F3A);
                pc = 0x528F3A;
                continue;
            }
            0x528F3A => {
                ecx = self.m.r32(esi.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x528F4A; continue; }
                pc = 0x528F41;
                continue;
            }
            0x528F41 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528F4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F4A);
                pc = 0x528F4A;
                continue;
            }
            0x528F4A => {
                ecx = self.m.r32(esi.wrapping_add(0x20));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x528F5A; continue; }
                pc = 0x528F51;
                continue;
            }
            0x528F51 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528F5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F5A);
                pc = 0x528F5A;
                continue;
            }
            0x528F5A => {
                edi = self.m.r32(esi.wrapping_add(0x24));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x528F79; continue; }
                pc = 0x528F61;
                continue;
            }
            0x528F61 => {
                ecx = self.m.r32(edi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x528F70; continue; }
                pc = 0x528F67;
                continue;
            }
            0x528F67 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528F70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F70);
                pc = 0x528F70;
                continue;
            }
            0x528F70 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528F76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F76);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x528F79;
                continue;
            }
            0x528F79 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x528));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528F8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fd300(&mut r) { self.gen_bt.push(0x528F8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528F8A);
                edx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x528));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x528FA4; continue; }
                pc = 0x528F9C;
                continue;
            }
            0x528F9C => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528FA4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528FA4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528FA4);
                pc = 0x528FA4;
                continue;
            }
            0x528FA4 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x52C));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x528FBD; continue; }
                pc = 0x528FB4;
                continue;
            }
            0x528FB4 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528FBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528FBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528FBA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x528FBD;
                continue;
            }
            0x528FBD => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x530));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x528FD5; continue; }
                pc = 0x528FCD;
                continue;
            }
            0x528FCD => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528FD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x528FD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528FD5);
                pc = 0x528FD5;
                continue;
            }
            0x528FD5 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x524));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x528FEE; continue; }
                pc = 0x528FE5;
                continue;
            }
            0x528FE5 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x528FEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x528FEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x528FEB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x528FEE;
                continue;
            }
            0x528FEE => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x534));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x529006; continue; }
                pc = 0x528FFE;
                continue;
            }
            0x528FFE => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529006);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529006); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x529006);
                pc = 0x529006;
                continue;
            }
            0x529006 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                edi = self.m.r32(eax.wrapping_add(0x51C));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x529051; continue; }
                pc = 0x529016;
                continue;
            }
            0x529016 => {
                eax = self.m.r32(edi.wrapping_add(0x1C));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x529026; continue; }
                pc = 0x52901D;
                continue;
            }
            0x52901D => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529023);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x529023); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x529023);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x529026;
                continue;
            }
            0x529026 => {
                self.m.w32(edi.wrapping_add(0x1C), (ebx));
                self.m.w32(edi.wrapping_add(0x20), (ebx));
                self.m.w32(edi.wrapping_add(0x24), (ebx));
                eax = self.m.r32(edi.wrapping_add(8));
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x52903F; continue; }
                pc = 0x529036;
                continue;
            }
            0x529036 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52903C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x52903C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x52903C);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x52903F;
                continue;
            }
            0x52903F => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(8), (ebx));
                self.m.w32(edi.wrapping_add(0xC), (ebx));
                self.m.w32(edi.wrapping_add(0x10), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52904E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x52904E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x52904E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x529051;
                continue;
            }
            0x529051 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5290BB; continue; }
                pc = 0x52905F;
                continue;
            }
            0x52905F => {
                edi = self.m.r32(eax.wrapping_add(0x540));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x529082; continue; }
                pc = 0x529069;
                continue;
            }
            0x529069 => {
                ecx = self.m.r32(edi.wrapping_add(0x34));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x529079; continue; }
                pc = 0x529070;
                continue;
            }
            0x529070 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529079);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529079); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x529079);
                pc = 0x529079;
                continue;
            }
            0x529079 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52907F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x52907F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x52907F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x529082;
                continue;
            }
            0x529082 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edi = self.m.r32(ecx.wrapping_add(0x544));
                fl_a = edi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5290BB; continue; }
                pc = 0x529092;
                continue;
            }
            0x529092 => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5290A2; continue; }
                pc = 0x529099;
                continue;
            }
            0x529099 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5290A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5290A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x5290A2);
                pc = 0x5290A2;
                continue;
            }
            0x5290A2 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5290B2; continue; }
                pc = 0x5290A9;
                continue;
            }
            0x5290A9 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5290B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5290B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x5290B2);
                pc = 0x5290B2;
                continue;
            }
            0x5290B2 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5290B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5290B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x5290B8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5290BB;
                continue;
            }
            0x5290BB => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x510));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5290CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5290CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x5290CD);
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x514));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5290DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5290DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x5290DF);
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x518));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5290F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5290F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x5290F1);
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x529130; continue; }
                pc = 0x529102;
                continue;
            }
            0x529102 => {
                ebx = self.m.r32(eax.wrapping_add(0x548));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x529130; continue; }
                pc = 0x52910C;
                continue;
            }
            0x52910C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x1B8)); fl_b = 0;
                edi = ebx.wrapping_add(0x1B8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529127; continue; }
                pc = 0x52911B;
                continue;
            }
            0x52911B => {
                eax = self.m.r32(ebx);
                let addo = 0x7650;
                eax = eax.wrapping_add(0x7650);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529127);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526000(&mut r) { self.gen_bt.push(0x529127); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x529127);
                pc = 0x529127;
                continue;
            }
            0x529127 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52912D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x52912D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x52912D);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x529130;
                continue;
            }
            0x529130 => {
                esi = self.m.r32(esi.wrapping_add(0x488));
                fl_a = (((self.m.r8(esi.wrapping_add(0x7E2B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52914E; continue; }
                pc = 0x52913F;
                continue;
            }
            0x52913F => {
                ecx = self.m.r32(esi.wrapping_add(0x550));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52914B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0d2b(&mut r) { self.gen_bt.push(0x52914B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x528CD0, 0x52914B);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x52914E;
                continue;
            }
            0x52914E => {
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

    /// WA 0x529160 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_529160(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x529160, 0);
        let mut pc = 0x529160u32;
        loop {
            match pc {
            0x529160 => {
                fl_a = esp; fl_b = 0x50;
                esp = esp.wrapping_sub(0x50);
                eax = self.m.r32(esp.wrapping_add(0x64));
                ecx = self.m.r32(esp.wrapping_add(0x60));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x5C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52917E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x52917E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52917E);
                esi = self.m.r32(ebp.wrapping_add(0x488));
                ebx = self.m.r32(esi.wrapping_add(0x72DC));
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x72D8));
                edi = edx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x50), (ecx));
                self.m.w32(esp.wrapping_add(0x54), (edi));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5291AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5291AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5291AE);
                ecx = eax;
                edi = edx;
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5291BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x5291BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5291BE);
                fl_a = self.m.r32(esi.wrapping_add(0x7EF8)); fl_b = 0;
                edi = self.m.r32(ebp.wrapping_add(0xEC));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                self.m.w32(esp.wrapping_add(0x34), (edi));
                if fl_a == fl_b { pc = 0x529681; continue; }
                pc = 0x5291DD;
                continue;
            }
            0x5291DD => {
                edx = self.m.r32(ebp.wrapping_add(0xC8));
                edx = edx | self.m.r32(ebp.wrapping_add(0xCC));
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x52920B; continue; }
                pc = 0x5291EB;
                continue;
            }
            0x5291EB => {
                ecx = self.m.r32(esp.wrapping_add(0x68));
                eax = self.m.r32(esp.wrapping_add(0x6C));
                self.m.w32(ebp.wrapping_add(0xC8), (ecx));
                self.m.w32(ebp.wrapping_add(0xCC), (eax));
                self.m.w32(ebp.wrapping_add(0xD0), (ecx));
                self.m.w32(ebp.wrapping_add(0xD4), (eax));
                pc = 0x52920B;
                continue;
            }
            0x52920B => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529212);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_537060(&mut r) { self.gen_bt.push(0x529212); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529212);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5292F5; continue; }
                pc = 0x52921A;
                continue;
            }
            0x52921A => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5292F5; continue; }
                pc = 0x529222;
                continue;
            }
            0x529222 => {
                eax = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xEF3C));
                ecx = self.m.r32(esp.wrapping_add(0x74));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x74));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x74), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529242);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x529242); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529242);
                edi = eax;
                ebx = edx;
                pc = 0x529246;
                continue;
            }
            0x529246 => {
                edx = self.m.r32(esp.wrapping_add(0x44));
                eax = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                pc = 0x529252;
                continue;
            }
            0x529252 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529259);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x529259); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529259);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                self.m.w32(esp.wrapping_add(0x30), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529268);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52abf0(&mut r) { self.gen_bt.push(0x529268); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529268);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x68));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x6C));
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                fl_a = (((self.m.r8(esp.wrapping_add(0x64)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(ebp.wrapping_add(0xC8), (ecx));
                self.m.w32(ebp.wrapping_add(0xCC), (eax));
                if fl_a == fl_b { pc = 0x5292C5; continue; }
                pc = 0x52928C;
                continue;
            }
            0x52928C => {
                edi = self.m.r32(esp.wrapping_add(0x68));
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0xD0));
                edi = edi.wrapping_sub(self.m.r32(ebp.wrapping_add(0xD0)));
                ebx = self.m.r32(esp.wrapping_add(0x6C));
                { let c = (fl_a < fl_b) as u32; let a = ebx; let b = self.m.r32(ebp.wrapping_add(0xD4)); fl_a = a; fl_b = b; fl_c = c; }
                ebx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                if (fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c) as i32) < 0 { pc = 0x5292D2; continue; }
                pc = 0x5292A2;
                continue;
            }
            0x5292A2 => {
                if (fl_a as i32 as i64) > ((fl_b as i32 as i64) + fl_c as i64) { pc = 0x5292A8; continue; }
                pc = 0x5292A4;
                continue;
            }
            0x5292A4 => {
                fl_a = edi & edi; fl_b = 0;
                if false { pc = 0x5292D2; continue; }
                pc = 0x5292A8;
                continue;
            }
            0x5292A8 => {
                ecx = self.m.r32(esp.wrapping_add(0x74));
                edx = self.m.r32(esp.wrapping_add(0x70));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5292BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5292BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5292BB);
                fl_a = ebx; fl_b = edx;
                if fl_a > fl_b { pc = 0x5292D2; continue; }
                pc = 0x5292BF;
                continue;
            }
            0x5292BF => {
                if fl_a < fl_b { pc = 0x5292C5; continue; }
                pc = 0x5292C1;
                continue;
            }
            0x5292C1 => {
                fl_a = edi; fl_b = eax;
                if fl_a > fl_b { pc = 0x5292D2; continue; }
                pc = 0x5292C5;
                continue;
            }
            0x5292C5 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x45C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x52936C; continue; }
                pc = 0x5292D2;
                continue;
            }
            0x5292D2 => {
                esi = self.m.r32(esp.wrapping_add(0x68));
                eax = self.m.r32(esp.wrapping_add(0x6C));
                self.m.w32(ebp.wrapping_add(0x45C), (1));
                self.m.w32(ebp.wrapping_add(0xD0), (esi));
                self.m.w32(ebp.wrapping_add(0xD4), (eax));
                pc = 0x5293A9;
                continue;
            }
            0x5292F5 => {
                edi = self.m.r32(esp.wrapping_add(0x68));
                edx = self.m.r32(esp.wrapping_add(0x6C));
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0xC8));
                edi = edi.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC8)));
                ebx = edx;
                { let c = (fl_a < fl_b) as u32; let a = ebx; let b = self.m.r32(ebp.wrapping_add(0xCC)); fl_a = a; fl_b = b; fl_c = c; }
                ebx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                self.m.w8(esp.wrapping_add(0x64), (1) as u8);
                if (fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c) as i32) < 0 { pc = 0x529331; continue; }
                pc = 0x529312;
                continue;
            }
            0x529312 => {
                if (fl_a as i32 as i64) > ((fl_b as i32 as i64) + fl_c as i64) { pc = 0x529318; continue; }
                pc = 0x529314;
                continue;
            }
            0x529314 => {
                fl_a = edi & edi; fl_b = 0;
                if false { pc = 0x529331; continue; }
                pc = 0x529318;
                continue;
            }
            0x529318 => {
                eax = self.m.r32(esp.wrapping_add(0x74));
                ecx = self.m.r32(esp.wrapping_add(0x70));
                ecx = (ecx >> 2) | (eax.wrapping_shl(30));
                fl_a = ecx; fl_b = 0;
                fl_c = (eax >> (2 - 1)) & 1;
                eax = (eax >> (2 & 31));
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                if fl_a < fl_b { pc = 0x529346; continue; }
                pc = 0x52932B;
                continue;
            }
            0x52932B => {
                if fl_a > fl_b { pc = 0x529331; continue; }
                pc = 0x52932D;
                continue;
            }
            0x52932D => {
                fl_a = edi; fl_b = ecx;
                if fl_a <= fl_b { pc = 0x529346; continue; }
                pc = 0x529331;
                continue;
            }
            0x529331 => {
                eax = self.m.r32(esp.wrapping_add(0x68));
                self.m.w32(ebp.wrapping_add(0xC8), (eax));
                self.m.w32(ebp.wrapping_add(0xCC), (edx));
                pc = 0x52928C;
                continue;
            }
            0x529346 => {
                ecx = self.m.r32(esi.wrapping_add(0x24));
                edx = self.m.r32(esi.wrapping_add(0x72DC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xD988));
                if fl_a == fl_b { pc = 0x529246; continue; }
                pc = 0x52935B;
                continue;
            }
            0x52935B => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                eax = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                pc = 0x529252;
                continue;
            }
            0x52936C => {
                eax = self.m.r32(esp.wrapping_add(0x70));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52937C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x52937C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52937C);
                ecx = self.m.r32(esp.wrapping_add(0x70));
                eax = eax & 1;
                fl_a = eax; fl_b = 0;
                { let v = (self.m.r32(ebp.wrapping_add(0x45C)) ^ eax); self.m.w32(ebp.wrapping_add(0x45C), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0x45C)); fl_b = 0;
                eax = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x6C));
                esi = eax;
                { let c = (fl_a < fl_b) as u32; let a = esi; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                esi = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                self.m.w32(ebp.wrapping_add(0xD4), (esi));
                esi = self.m.r32(esp.wrapping_add(0x68));
                self.m.w32(ebp.wrapping_add(0xD0), (ecx));
                pc = 0x5293A9;
                continue;
            }
            0x5293A9 => {
                edx = self.m.r32(ebp.wrapping_add(0xC0));
                edx = edx | self.m.r32(ebp.wrapping_add(0xC4));
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5293C3; continue; }
                pc = 0x5293B7;
                continue;
            }
            0x5293B7 => {
                self.m.w32(ebp.wrapping_add(0xC0), (esi));
                self.m.w32(ebp.wrapping_add(0xC4), (eax));
                pc = 0x5293C3;
                continue;
            }
            0x5293C3 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x64)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5293EA; continue; }
                pc = 0x5293CA;
                continue;
            }
            0x5293CA => {
                edi = esi;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0xC0));
                edi = edi.wrapping_sub(self.m.r32(ebp.wrapping_add(0xC0)));
                ebx = eax;
                { let c = (fl_a < fl_b) as u32; let a = ebx; let b = self.m.r32(ebp.wrapping_add(0xC4)); fl_a = a; fl_b = b; fl_c = c; }
                ebx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x5293EA; continue; }
                pc = 0x5293DE;
                continue;
            }
            0x5293DE => {
                if (fl_a as i32) < 0 { pc = 0x5293E4; continue; }
                pc = 0x5293E0;
                continue;
            }
            0x5293E0 => {
                fl_a = edi & edi; fl_b = 0;
                if true { pc = 0x5293EA; continue; }
                pc = 0x5293E4;
                continue;
            }
            0x5293E4 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5293F6;
                continue;
            }
            0x5293EA => {
                self.m.w32(ebp.wrapping_add(0xC0), (esi));
                self.m.w32(ebp.wrapping_add(0xC4), (eax));
                pc = 0x5293F6;
                continue;
            }
            0x5293F6 => {
                eax = ebx;
                ecx = ebx;
                eax = eax & 0x7FFFFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x70));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                { let v = ({ let a = esp.wrapping_add(0x28); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                ecx = ecx & 0x80000000;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                edx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x28), (edx));
                { let v = ({ let a = esp.wrapping_add(0x28); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = self.m.r32(esp.wrapping_add(0x74));
                { let n = self.fpu.len(); let v = self.fpu[n - 1]; self.fpu[n - 1] = -v; }
                ecx = eax;
                { let v = self.fpu[self.fpu.len() - 1 - 1] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                eax = eax & 0x7FFFFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                { let v = ({ let a = esp.wrapping_add(0x28); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                ecx = ecx & 0x80000000;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                self.m.w32(esp.wrapping_add(0x28), (edx));
                { let v = ({ let a = esp.wrapping_add(0x28); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let n = self.fpu.len(); let v = self.fpu[n - 1]; self.fpu[n - 1] = -v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = self.fpu[self.fpu.len() - 1 - 1]; self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797F8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = ({ let a = 0x6797C8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52946D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x52946D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52946D);
                esi = eax;
                fl_a = esi; fl_b = 0x1333;
                self.m.w32(esp.wrapping_add(0x28), (esi));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52948B; continue; }
                pc = 0x52947B;
                continue;
            }
            0x52947B => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x64)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52948B; continue; }
                pc = 0x529482;
                continue;
            }
            0x529482 => {
                esi = 0x1333;
                self.m.w32(esp.wrapping_add(0x28), (esi));
                pc = 0x52948B;
                continue;
            }
            0x52948B => {
                { let v = self.fpu[self.fpu.len() - 1 - 2]; self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797F0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x48); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                { let v = self.fpu[self.fpu.len() - 1 - 2] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 2] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] * self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5294A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x5294A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5294A0);
                fl_a = eax; fl_b = 0x2666;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5294BA; continue; }
                pc = 0x5294AB;
                continue;
            }
            0x5294AB => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x64)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5294BA; continue; }
                pc = 0x5294B2;
                continue;
            }
            0x5294B2 => {
                self.m.w32(esp.wrapping_add(0x18), (0x2666));
                pc = 0x5294BA;
                continue;
            }
            0x5294BA => {
                { let n = self.fpu.len(); self.fpu.swap(n - 1, n - 1 - 1); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797E8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x50); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                { let v = self.fpu[self.fpu.len() - 1 - 0] / self.fpu[self.fpu.len() - 1 - 1]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5294CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_60681c(&mut r) { self.gen_bt.push(0x5294CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5294CD);
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797C8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5294D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x5294D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5294D8);
                ecx = 0x10000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(ecx);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 0x36; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5294F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5294F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5294F4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x529505; continue; }
                pc = 0x5294F8;
                continue;
            }
            0x5294F8 => {
                ecx = self.m.r32(0x7A0884);
                self.m.w32(ecx.wrapping_add(0x68), (1));
                pc = 0x529505;
                continue;
            }
            0x529505 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529517);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534ca0(&mut r) { self.gen_bt.push(0x529517); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529517);
                fl_a = (((self.m.r8(esp.wrapping_add(0x64)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x5295CA; continue; }
                pc = 0x529522;
                continue;
            }
            0x529522 => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x44));
                if fl_a > fl_b { pc = 0x5295CA; continue; }
                pc = 0x529530;
                continue;
            }
            0x529530 => {
                if fl_a < fl_b { pc = 0x529540; continue; }
                pc = 0x529532;
                continue;
            }
            0x529532 => {
                edx = self.m.r32(esp.wrapping_add(0x38));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x40));
                if fl_a >= fl_b { pc = 0x5295CA; continue; }
                pc = 0x529540;
                continue;
            }
            0x529540 => {
                eax = self.m.r32(esp.wrapping_add(0x3C));
                ecx = self.m.r32(esp.wrapping_add(0x38));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x32; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529553);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x529553); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529553);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = edx;
                edx = edx & 0x7FFFFFFF;
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                { let v = ({ let a = esp.wrapping_add(0x18); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                eax = eax & 0x80000000;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x18), (0));
                { let v = ({ let a = esp.wrapping_add(0x18); ((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) as i64 as f64 }); self.fpu.push(v); }
                { let n = self.fpu.len(); let v = self.fpu[n - 1]; self.fpu[n - 1] = -v; }
                { let v = self.fpu[self.fpu.len() - 1 - 1] + self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                self.fpu.pop();
                { let v = ({ let a = esp.wrapping_add(0x48); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                { let v = self.fpu[self.fpu.len() - 1 - 1] / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1 - 1] = v; }
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797C8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529591);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x529591); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529591);
                { let v = ({ let a = esp.wrapping_add(0x50); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }) / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1] = v; }
                self.m.w32(esp.wrapping_add(0x64), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52959E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_60681c(&mut r) { self.gen_bt.push(0x52959E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52959E);
                { let v = self.fpu[self.fpu.len() - 1 - 0] * ({ let a = 0x6797C8; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5295A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x5295A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5295A9);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x10000;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5295BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5295BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5295BE);
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5295EC;
                continue;
            }
            0x5295CA => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                esi = self.m.r32(esp.wrapping_add(0x20));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x74), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5295E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5295E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5295E4);
                { let v = self.m.r32(esp.wrapping_add(0x44)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x44)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5295EC;
                continue;
            }
            0x5295EC => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5295F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x5295F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5295F3);
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x68));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52960B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52aaa0(&mut r) { self.gen_bt.push(0x52960B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52960B);
                eax = self.m.r32(esp.wrapping_add(0x74));
                ecx = self.m.r32(esp.wrapping_add(0x70));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x38));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529620);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52a9c0(&mut r) { self.gen_bt.push(0x529620); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529620);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x529638; continue; }
                pc = 0x52962C;
                continue;
            }
            0x52962C => {
                eax = self.m.r32(eax.wrapping_add(8));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529638);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529638); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529638);
                pc = 0x529638;
                continue;
            }
            0x529638 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52964B; continue; }
                pc = 0x529645;
                continue;
            }
            0x529645 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52964B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5464e0(&mut r) { self.gen_bt.push(0x52964B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52964B);
                pc = 0x52964B;
                continue;
            }
            0x52964B => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(4));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52965B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52965B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52965B);
                fl_a = self.m.r32(ebp.wrapping_add(0x410)); fl_b = 0;
                if fl_a != fl_b { pc = 0x529681; continue; }
                pc = 0x529664;
                continue;
            }
            0x529664 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 0xD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529675);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529675); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529675);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ecx.wrapping_add(0x7E9C), (eax));
                pc = 0x529681;
                continue;
            }
            0x529681 => {
                edx = self.m.r32(ebp.wrapping_add(0x98));
                edx = edx | self.m.r32(ebp.wrapping_add(0x9C));
                fl_a = edx; fl_b = 0;
                if fl_a != 0 { pc = 0x5296A3; continue; }
                pc = 0x52968F;
                continue;
            }
            0x52968F => {
                eax = self.m.r32(esp.wrapping_add(0x68));
                ecx = self.m.r32(esp.wrapping_add(0x6C));
                self.m.w32(ebp.wrapping_add(0x98), (eax));
                self.m.w32(ebp.wrapping_add(0x9C), (ecx));
                pc = 0x5296A3;
                continue;
            }
            0x5296A3 => {
                eax = self.m.r32(esp.wrapping_add(0x68));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x98));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_add(0x98)));
                ebx = self.m.r32(esp.wrapping_add(0x6C));
                { let c = (fl_a < fl_b) as u32; let a = ebx; let b = self.m.r32(ebp.wrapping_add(0x9C)); fl_a = a; fl_b = b; fl_c = c; }
                ebx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                self.m.w32(esp.wrapping_add(0x28), (eax));
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                if (fl_a as i32) > 0 { pc = 0x5296D5; continue; }
                pc = 0x5296C3;
                continue;
            }
            0x5296C3 => {
                if (fl_a as i32) < 0 { pc = 0x5296C9; continue; }
                pc = 0x5296C5;
                continue;
            }
            0x5296C5 => {
                fl_a = eax & eax; fl_b = 0;
                if true { pc = 0x5296D5; continue; }
                pc = 0x5296C9;
                continue;
            }
            0x5296C9 => {
                self.m.w32(esp.wrapping_add(0x28), (0));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x529717;
                continue;
            }
            0x5296D5 => {
                edx = self.m.r32(esp.wrapping_add(0x3C));
                esi = self.m.r32(esp.wrapping_add(0x74));
                eax = self.m.r32(esp.wrapping_add(0x38));
                edi = self.m.r32(esp.wrapping_add(0x70));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = (edi >> 2) | (esi.wrapping_shl(30));
                fl_a = edi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (esi >> (2 - 1)) & 1;
                esi = (esi >> (2 & 31));
                fl_a = esi; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5296F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x5296F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5296F7);
                fl_a = esi; fl_b = edx;
                if fl_a > fl_b { pc = 0x529705; continue; }
                pc = 0x5296FB;
                continue;
            }
            0x5296FB => {
                if fl_a < fl_b { pc = 0x529701; continue; }
                pc = 0x5296FD;
                continue;
            }
            0x5296FD => {
                fl_a = edi; fl_b = eax;
                if fl_a >= fl_b { pc = 0x529705; continue; }
                pc = 0x529701;
                continue;
            }
            0x529701 => {
                edi = eax;
                esi = edx;
                pc = 0x529705;
                continue;
            }
            0x529705 => {
                fl_a = ebx; fl_b = esi;
                if fl_a < fl_b { pc = 0x52971B; continue; }
                pc = 0x529709;
                continue;
            }
            0x529709 => {
                if fl_a > fl_b { pc = 0x529711; continue; }
                pc = 0x52970B;
                continue;
            }
            0x52970B => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = edi;
                if fl_a <= fl_b { pc = 0x52971B; continue; }
                pc = 0x529711;
                continue;
            }
            0x529711 => {
                self.m.w32(esp.wrapping_add(0x28), (edi));
                ebx = esi;
                pc = 0x529717;
                continue;
            }
            0x529717 => {
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                pc = 0x52971B;
                continue;
            }
            0x52971B => {
                esi = self.m.r32(ebp.wrapping_add(0xEC));
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x529791; continue; }
                pc = 0x529725;
                continue;
            }
            0x529725 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x529791; continue; }
                pc = 0x529737;
                continue;
            }
            0x529737 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529791; continue; }
                pc = 0x529745;
                continue;
            }
            0x529745 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52974C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_537060(&mut r) { self.gen_bt.push(0x52974C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52974C);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x64), ((eax & 0xFF)) as u8);
                if fl_a != 0 { pc = 0x529776; continue; }
                pc = 0x529754;
                continue;
            }
            0x529754 => {
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529768);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x529768); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529768);
                ebx = edx;
                self.m.w32(esp.wrapping_add(0x28), (eax));
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x64)) as u32)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                pc = 0x529776;
                continue;
            }
            0x529776 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x529783; continue; }
                pc = 0x52977A;
                continue;
            }
            0x52977A => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529781);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52caf0(&mut r) { self.gen_bt.push(0x529781); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529781);
                pc = 0x529791;
                continue;
            }
            0x529783 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x529791; continue; }
                pc = 0x529787;
                continue;
            }
            0x529787 => {
                self.m.w32(ebp.wrapping_add(0xEC), (0));
                pc = 0x529791;
                continue;
            }
            0x529791 => {
                eax = self.m.r32(0x7A0884);
                edx = self.m.r32(eax.wrapping_add(0x90));
                edx = edx | self.m.r32(eax.wrapping_add(0x94));
                fl_a = edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5297B9; continue; }
                pc = 0x5297A4;
                continue;
            }
            0x5297A4 => {
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A39C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5297AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5297AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5297AF);
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x5297C7;
                continue;
            }
            0x5297B9 => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5297BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5297BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5297BF);
                eax = eax.wrapping_mul(0x3E8);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5297C7;
                continue;
            }
            0x5297C7 => {
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0xA0));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_add(0xA0)));
                { let c = (fl_a < fl_b) as u32; let a = ecx; let b = self.m.r32(ebp.wrapping_add(0xA4)); fl_a = a; fl_b = b; fl_c = c; }
                ecx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                esi = self.m.r32(ecx.wrapping_add(0x1C));
                fl_a = esi; fl_b = edi;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                self.m.w32(esp.wrapping_add(0x64), (edi));
                if fl_a == fl_b { pc = 0x529807; continue; }
                pc = 0x5297EE;
                continue;
            }
            0x5297EE => {
                edx = self.m.r32(esp.wrapping_add(0x74));
                eax = self.m.r32(esp.wrapping_add(0x70));
                ecx = self.m.r32(esp.wrapping_add(0x6C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x6C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529807);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53df00(&mut r) { self.gen_bt.push(0x529807); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529807);
                pc = 0x529807;
                continue;
            }
            0x529807 => {
                esi = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x529827; continue; }
                pc = 0x529819;
                continue;
            }
            0x529819 => {
                ecx = self.m.r32(esi.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xF344));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x529850; continue; }
                pc = 0x529827;
                continue;
            }
            0x529827 => {
                eax = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = ebx; fl_b = eax;
                if fl_a > fl_b { pc = 0x529850; continue; }
                pc = 0x52982F;
                continue;
            }
            0x52982F => {
                if fl_a < fl_b { pc = 0x52983B; continue; }
                pc = 0x529831;
                continue;
            }
            0x529831 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x38));
                if fl_a >= fl_b { pc = 0x529850; continue; }
                pc = 0x52983B;
                continue;
            }
            0x52983B => {
                fl_a = (((self.m.r8(0x8ACE34) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x529850; continue; }
                pc = 0x529844;
                continue;
            }
            0x529844 => {
                ecx = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                pc = 0x529850;
                continue;
            }
            0x529850 => {
                eax = ebp;
                self.m.w8(0x8ACE34, (1) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52985E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_537060(&mut r) { self.gen_bt.push(0x52985E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x52985E);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5298D9; continue; }
                pc = 0x529862;
                continue;
            }
            0x529862 => {
                eax = self.m.r32(ebp.wrapping_add(0xEC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5298D9; continue; }
                pc = 0x52986C;
                continue;
            }
            0x52986C => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x529877; continue; }
                pc = 0x52986E;
                continue;
            }
            0x52986E => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0xEC), (eax));
                pc = 0x529877;
                continue;
            }
            0x529877 => {
                edx = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF3C));
                ecx = self.m.r32(esi.wrapping_add(0x8158));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x815C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529896);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x529896); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529896);
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x8160));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x8160)));
                self.m.w32(esi.wrapping_add(0x8150), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x8150));
                self.m.w32(eax.wrapping_add(0x8154), (edx));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                let addo = 0x320000;
                { let v = (self.m.r32(eax.wrapping_add(0x8158)).wrapping_add(0x320000)); self.m.w32(eax.wrapping_add(0x8158), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x8158)); fl_b = addo;
                esi = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x815C)).wrapping_add(edi).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(eax.wrapping_add(0x815C), v); }
                eax = self.m.r32(0x7A0884);
                self.m.w32(eax.wrapping_add(0x44), (esi));
                pc = 0x5298DE;
                continue;
            }
            0x5298D9 => {
                esi = 1;
                pc = 0x5298DE;
                continue;
            }
            0x5298DE => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xEF3C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x52992B; continue; }
                pc = 0x5298EF;
                continue;
            }
            0x5298EF => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                ecx = self.m.r32(ecx.wrapping_add(0xF350));
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x529909; continue; }
                pc = 0x5298FF;
                continue;
            }
            0x5298FF => {
                if fl_a != fl_b { pc = 0x52992B; continue; }
                pc = 0x529901;
                continue;
            }
            0x529901 => {
                fl_a = self.m.r32(eax.wrapping_add(0x8150)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52992B; continue; }
                pc = 0x529909;
                continue;
            }
            0x529909 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x474)); fl_b = esi;
                if fl_a == fl_b { pc = 0x52992B; continue; }
                pc = 0x529911;
                continue;
            }
            0x529911 => {
                self.m.w32(ebp.wrapping_add(0x474), (esi));
                self.m.w32(ebp.wrapping_add(0x480), (0x10000));
                self.m.w32(ebp.wrapping_add(0x484), (5));
                pc = 0x52992B;
                continue;
            }
            0x52992B => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xEF3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5299BB; continue; }
                pc = 0x52993D;
                continue;
            }
            0x52993D => {
                edx = self.m.r32(ecx.wrapping_add(0xF344));
                ecx = self.m.r32(ecx.wrapping_add(0xF350));
                esi = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                fl_a = esi; fl_b = ecx;
                if fl_a > fl_b { pc = 0x5299BB; continue; }
                pc = 0x529957;
                continue;
            }
            0x529957 => {
                fl_a = self.m.r32(eax.wrapping_add(0x8150)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529BA2; continue; }
                pc = 0x529967;
                continue;
            }
            0x529967 => {
                edx = self.m.r32(0x7A0884);
                fl_a = self.m.r32(edx.wrapping_add(0x5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x529979; continue; }
                pc = 0x529973;
                continue;
            }
            0x529973 => {
                fl_a = self.m.r32(eax.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x529980; continue; }
                pc = 0x529979;
                continue;
            }
            0x529979 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529980);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52a910(&mut r) { self.gen_bt.push(0x529980); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529980);
                pc = 0x529980;
                continue;
            }
            0x529980 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x38);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x78);
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5299A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_529f30(&mut r) { self.gen_bt.push(0x5299A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x5299A4);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x529BA2; continue; }
                pc = 0x5299AC;
                continue;
            }
            0x5299AC => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x529B94;
                continue;
            }
            0x5299BB => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                ecx = ecx | self.m.r32(esp.wrapping_add(0x2C));
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x529BA2; continue; }
                pc = 0x5299C9;
                continue;
            }
            0x5299C9 => {
                edx = self.m.r32(ebp.wrapping_add(0xAC));
                eax = self.m.r32(ebp.wrapping_add(0xB4));
                fl_a = edx; fl_b = eax;
                ecx = self.m.r32(ebp.wrapping_add(0xA8));
                ebx = self.m.r32(ebp.wrapping_add(0xB0));
                if fl_a < fl_b { pc = 0x5299EB; continue; }
                pc = 0x5299E5;
                continue;
            }
            0x5299E5 => {
                if fl_a > fl_b { pc = 0x5299EF; continue; }
                pc = 0x5299E7;
                continue;
            }
            0x5299E7 => {
                fl_a = ecx; fl_b = ebx;
                if fl_a >= fl_b { pc = 0x5299EF; continue; }
                pc = 0x5299EB;
                continue;
            }
            0x5299EB => {
                ecx = ebx;
                edx = eax;
                pc = 0x5299EF;
                continue;
            }
            0x5299EF => {
                edi = self.m.r32(esp.wrapping_add(0x38));
                esi = self.m.r32(esp.wrapping_add(0x3C));
                fl_a = edi; fl_b = ecx;
                edi = edi.wrapping_sub(ecx);
                { let c = (fl_a < fl_b) as u32; let a = esi; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                esi = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if fl_a < fl_b { pc = 0x529A3B; continue; }
                pc = 0x529A01;
                continue;
            }
            0x529A01 => {
                if fl_a > fl_b { pc = 0x529A09; continue; }
                pc = 0x529A03;
                continue;
            }
            0x529A03 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x28));
                if fl_a <= fl_b { pc = 0x529A3B; continue; }
                pc = 0x529A09;
                continue;
            }
            0x529A09 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x529A33; continue; }
                pc = 0x529A1B;
                continue;
            }
            0x529A1B => {
                edx = self.m.r32(edx.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529A33; continue; }
                pc = 0x529A29;
                continue;
            }
            0x529A29 => {
                edi = self.m.r32(esp.wrapping_add(0x28));
                esi = self.m.r32(esp.wrapping_add(0x2C));
                pc = 0x529A3B;
                continue;
            }
            0x529A33 => {
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                pc = 0x529A3B;
                continue;
            }
            0x529A3B => {
                ecx = self.m.r32(0x7A0884);
                fl_a = self.m.r32(ecx.wrapping_add(0x5C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x529A53; continue; }
                pc = 0x529A47;
                continue;
            }
            0x529A47 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x529A86; continue; }
                pc = 0x529A53;
                continue;
            }
            0x529A53 => {
                let addo = edi;
                ebx = ebx.wrapping_add(edi);
                fl_a = ebx; fl_b = addo;
                eax = eax.wrapping_add(esi).wrapping_add((fl_a < fl_b) as u32);
                edx = ebx;
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(ebp.wrapping_add(0xB0), (ebx));
                self.m.w32(ebp.wrapping_add(0xB4), (eax));
                if fl_a != fl_b { pc = 0x529A86; continue; }
                pc = 0x529A6B;
                continue;
            }
            0x529A6B => {
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                if fl_a != fl_b { pc = 0x529A86; continue; }
                pc = 0x529A71;
                continue;
            }
            0x529A71 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xB0), (eax));
                self.m.w32(ebp.wrapping_add(0xB4), (eax));
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529A86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52a910(&mut r) { self.gen_bt.push(0x529A86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529A86);
                pc = 0x529A86;
                continue;
            }
            0x529A86 => {
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529A8D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534880(&mut r) { self.gen_bt.push(0x529A8D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529A8D);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x529B06; continue; }
                pc = 0x529A91;
                continue;
            }
            0x529A91 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = edi;
                { let v = (self.m.r32(ebp.wrapping_add(0xA8)).wrapping_add(edi)); self.m.w32(ebp.wrapping_add(0xA8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xA8)); fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0xA8));
                self.m.w32(ebp.wrapping_add(0xB8), (eax));
                { let v = (self.m.r32(ebp.wrapping_add(0xAC)).wrapping_add(esi).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_add(0xAC), v); }
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x38));
                self.m.w32(ebp.wrapping_add(0xBC), (eax));
                if fl_a != fl_b { pc = 0x529AE2; continue; }
                pc = 0x529AB7;
                continue;
            }
            0x529AB7 => {
                edx = self.m.r32(ebp.wrapping_add(0xAC));
                fl_a = edx; fl_b = self.m.r32(esp.wrapping_add(0x3C));
                if fl_a != fl_b { pc = 0x529AE2; continue; }
                pc = 0x529AC3;
                continue;
            }
            0x529AC3 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_add(0xA8), (eax));
                self.m.w32(ebp.wrapping_add(0xAC), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x529B51;
                continue;
            }
            0x529AE2 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x529B8A; continue; }
                pc = 0x529AF8;
                continue;
            }
            0x529AF8 => {
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                pc = 0x529B80;
                continue;
            }
            0x529B06 => {
                let addo = edi;
                { let v = (self.m.r32(ebp.wrapping_add(0xB8)).wrapping_add(edi)); self.m.w32(ebp.wrapping_add(0xB8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xB8)); fl_b = addo;
                edx = self.m.r32(esp.wrapping_add(0x3C));
                ecx = self.m.r32(ebp.wrapping_add(0xB8));
                { let v = (self.m.r32(ebp.wrapping_add(0xBC)).wrapping_add(esi).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(ebp.wrapping_add(0xBC), v); }
                eax = self.m.r32(ebp.wrapping_add(0xBC));
                fl_a = eax; fl_b = edx;
                if fl_a < fl_b { pc = 0x529B62; continue; }
                pc = 0x529B26;
                continue;
            }
            0x529B26 => {
                if fl_a > fl_b { pc = 0x529B2E; continue; }
                pc = 0x529B28;
                continue;
            }
            0x529B28 => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x38));
                if fl_a < fl_b { pc = 0x529B62; continue; }
                pc = 0x529B2E;
                continue;
            }
            0x529B2E => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x38));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x38)));
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                edx = self.m.r32(esp.wrapping_add(0x10));
                self.m.w32(ebp.wrapping_add(0xB8), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_add(0xBC), (eax));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x38);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x529B51;
                continue;
            }
            0x529B51 => {
                eax = esp.wrapping_add(0x78);
                ecx = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529B5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_529f30(&mut r) { self.gen_bt.push(0x529B5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529B5C);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x529BA2; continue; }
                pc = 0x529B60;
                continue;
            }
            0x529B60 => {
                pc = 0x529B8A;
                continue;
            }
            0x529B62 => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x529B8A; continue; }
                pc = 0x529B74;
                continue;
            }
            0x529B74 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                pc = 0x529B80;
                continue;
            }
            0x529B80 => {
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529B8A; continue; }
                pc = 0x529B82;
                continue;
            }
            0x529B82 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x28)).wrapping_sub(edi)); self.m.w32(esp.wrapping_add(0x28), v); }
                { let c = (fl_a < fl_b) as u32; let a = self.m.r32(esp.wrapping_add(0x2C)); let b = esi; fl_a = a; fl_b = b; fl_c = c; }
                self.m.w32(esp.wrapping_add(0x2C), (fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c)));
                pc = 0x529B8A;
                continue;
            }
            0x529B8A => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x529B94;
                continue;
            }
            0x529B94 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529B9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52a840(&mut r) { self.gen_bt.push(0x529B9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529B9A);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52992B; continue; }
                pc = 0x529BA2;
                continue;
            }
            0x529BA2 => {
                eax = self.m.r32(esp.wrapping_add(0x64));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x529BB5; continue; }
                pc = 0x529BAC;
                continue;
            }
            0x529BAC => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(ebp.wrapping_add(0xE8)).wrapping_add(eax)); self.m.w32(ebp.wrapping_add(0xE8), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xE8)); fl_b = addo;
                pc = 0x529BB5;
                continue;
            }
            0x529BB5 => {
                esi = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xEF3C)); fl_b = edi;
                if fl_a != fl_b { pc = 0x529DAC; continue; }
                pc = 0x529BCA;
                continue;
            }
            0x529BCA => {
                eax = edx;
                fl_a = (((self.m.r8(eax.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x529CCD; continue; }
                pc = 0x529BD9;
                continue;
            }
            0x529BD9 => {
                ecx = self.m.r32(esi.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529CCD; continue; }
                pc = 0x529BEB;
                continue;
            }
            0x529BEB => {
                eax = self.m.r32(ebp.wrapping_add(0xAC));
                ecx = self.m.r32(ebp.wrapping_add(0xA8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529C04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x529C04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529C04);
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                ebx = self.m.r32(esp.wrapping_add(0x38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529C15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x529C15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529C15);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x8150), (eax));
                edx = self.m.r32(ebp.wrapping_add(0xB4));
                eax = self.m.r32(ebp.wrapping_add(0xB0));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529C34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x529C34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529C34);
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529C41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x529C41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529C41);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x8154), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xEC));
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529C7B; continue; }
                pc = 0x529C57;
                continue;
            }
            0x529C57 => {
                self.m.w32(ebp.wrapping_add(0xA8), (edi));
                self.m.w32(ebp.wrapping_add(0xAC), (edi));
                self.m.w32(ebp.wrapping_add(0xB0), (edi));
                self.m.w32(ebp.wrapping_add(0xB4), (edi));
                self.m.w32(ebp.wrapping_add(0xB8), (edi));
                self.m.w32(ebp.wrapping_add(0xBC), (edi));
                pc = 0x529C7B;
                continue;
            }
            0x529C7B => {
                esi = self.m.r32(ebp.wrapping_add(0x488));
                ebx = self.m.r32(esi.wrapping_add(0x72DC));
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x529C9F; continue; }
                pc = 0x529C8D;
                continue;
            }
            0x529C8D => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x72D8));
                if fl_a == fl_b { pc = 0x529D9C; continue; }
                pc = 0x529C9D;
                continue;
            }
            0x529C9D => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x529C9F;
                continue;
            }
            0x529C9F => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529CF2; continue; }
                pc = 0x529CA5;
                continue;
            }
            0x529CA5 => {
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x529CF2; continue; }
                pc = 0x529CA9;
                continue;
            }
            0x529CA9 => {
                self.m.w32(ebp.wrapping_add(0xA8), (edi));
                self.m.w32(ebp.wrapping_add(0xAC), (edi));
                self.m.w32(ebp.wrapping_add(0xB0), (edi));
                self.m.w32(ebp.wrapping_add(0xB4), (edi));
                self.m.w32(ebp.wrapping_add(0xB8), (edi));
                self.m.w32(ebp.wrapping_add(0xBC), (edi));
                pc = 0x529CCD;
                continue;
            }
            0x529CCD => {
                eax = self.m.r32(esp.wrapping_add(0x6C));
                self.m.w32(esi.wrapping_add(0x8150), (edi));
                edx = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(edx.wrapping_add(0x8154), (edi));
                edx = self.m.r32(esp.wrapping_add(0x68));
                self.m.w32(ebp.wrapping_add(0x98), (edx));
                pc = 0x529DC2;
                continue;
            }
            0x529CF2 => {
                ecx = self.m.r32(esp.wrapping_add(0x44));
                eax = self.m.r32(esi.wrapping_add(0x72D8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x44));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529D0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x529D0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529D0A);
                ecx = eax;
                edi = edx;
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529D1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x529D1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529D1A);
                edi = eax;
                eax = self.m.r32(esi.wrapping_add(0x8150));
                ebx = edx;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529D2E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x529D2E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529D2E);
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xA8), (eax));
                self.m.w32(ebp.wrapping_add(0xAC), (edx));
                eax = self.m.r32(esi.wrapping_add(0x8154));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529D51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x529D51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529D51);
                ecx = self.m.r32(ebp.wrapping_add(0xBC));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (edx >> (16 - 1)) & 1;
                edx = (edx >> (0x10 & 31));
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0xB0), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xB8));
                self.m.w32(ebp.wrapping_add(0xB4), (edx));
                edx = eax;
                edx = edx | ecx;
                fl_a = edx; fl_b = 0;
                if fl_a == 0 { pc = 0x529D9C; continue; }
                pc = 0x529D76;
                continue;
            }
            0x529D76 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529D7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x529D7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529D7F);
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x3C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529D90);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5e1530(&mut r) { self.gen_bt.push(0x529D90); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529D90);
                self.m.w32(ebp.wrapping_add(0xB8), (eax));
                self.m.w32(ebp.wrapping_add(0xBC), (edx));
                pc = 0x529D9C;
                continue;
            }
            0x529D9C => {
                edx = self.m.r32(esp.wrapping_add(0x68));
                eax = self.m.r32(esp.wrapping_add(0x6C));
                self.m.w32(ebp.wrapping_add(0x98), (edx));
                pc = 0x529DC2;
                continue;
            }
            0x529DAC => {
                ecx = self.m.r32(esp.wrapping_add(0x68));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x28));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x28)));
                eax = self.m.r32(esp.wrapping_add(0x6C));
                { let c = (fl_a < fl_b) as u32; let a = eax; let b = self.m.r32(esp.wrapping_add(0x2C)); fl_a = a; fl_b = b; fl_c = c; }
                eax = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                self.m.w32(ebp.wrapping_add(0x98), (ecx));
                pc = 0x529DC2;
                continue;
            }
            0x529DC2 => {
                self.m.w32(ebp.wrapping_add(0x9C), (eax));
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0x90));
                ecx = ecx | self.m.r32(eax.wrapping_add(0x94));
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x529DF0; continue; }
                pc = 0x529DDB;
                continue;
            }
            0x529DDB => {
                edx = esp.wrapping_add(0x68);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A39C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529DE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529DE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529DE6);
                eax = self.m.r32(esp.wrapping_add(0x68));
                ecx = self.m.r32(esp.wrapping_add(0x6C));
                pc = 0x529DFE;
                continue;
            }
            0x529DF0 => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529DF6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529DF6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529DF6);
                eax = eax.wrapping_mul(0x3E8);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x529DFE;
                continue;
            }
            0x529DFE => {
                self.m.w32(ebp.wrapping_add(0xA0), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x488));
                self.m.w32(ebp.wrapping_add(0xA4), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF914)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x529E8E; continue; }
                pc = 0x529E1D;
                continue;
            }
            0x529E1D => {
                fl_a = self.m.r32(ecx.wrapping_add(0xEF38)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x529E8E; continue; }
                pc = 0x529E25;
                continue;
            }
            0x529E25 => {
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                ecx = esp.wrapping_add(0x50);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D125A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529E3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f0a0(&mut r) { self.gen_bt.push(0x529E3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529E3A);
                edi = esp.wrapping_add(0x50);
                let addo = 0xFFFFFFFF;
                edi = edi.wrapping_add(0xFFFFFFFF);
                fl_a = edi; fl_b = addo;
                pc = 0x529E41;
                continue;
            }
            0x529E41 => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(1)) as u32)) & 0xFF);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x529E41; continue; }
                pc = 0x529E4B;
                continue;
            }
            0x529E4B => {
                edx = (edx & !0xFFFF) | (((self.m.r16(0x664DB8) as u32)) & 0xFFFF);
                self.m.w16(edi, ((edx & 0xFFFF)) as u16);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529E5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4e40(&mut r) { self.gen_bt.push(0x529E5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529E5A);
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x54);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529E69);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529E69); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529E69);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x529E86; continue; }
                pc = 0x529E71;
                continue;
            }
            0x529E71 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529E76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d4e40(&mut r) { self.gen_bt.push(0x529E76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529E76);
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529E7F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d5126(&mut r) { self.gen_bt.push(0x529E7F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529E7F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x529E8E; continue; }
                pc = 0x529E86;
                continue;
            }
            0x529E86 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A350);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529E8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529E8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529E8E);
                pc = 0x529E8E;
                continue;
            }
            0x529E8E => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x529EA3; continue; }
                pc = 0x529E9C;
                continue;
            }
            0x529E9C => {
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529EA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52db90(&mut r) { self.gen_bt.push(0x529EA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529EA3);
                pc = 0x529EA3;
                continue;
            }
            0x529EA3 => {
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                esi = (self.m.r16(edx.wrapping_add(0xF3B0)) as u32);
                fl_a = (((esi & 0xFFFF)) & 0xFFFF); fl_b = (((ebx & 0xFFFF)) & 0xFFFF);
                if fl_a == fl_b { pc = 0x529F19; continue; }
                pc = 0x529EB8;
                continue;
            }
            0x529EB8 => {
                edx = self.m.r32(ecx.wrapping_add(0x77D4));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                edx = (esi & 0xFFFF);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x529F19; continue; }
                pc = 0x529ED6;
                continue;
            }
            0x529ED6 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x474)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x529F19; continue; }
                pc = 0x529EDE;
                continue;
            }
            0x529EDE => {
                self.m.w32(ebp.wrapping_add(0x484), (4));
                self.m.w32(ebp.wrapping_add(0x47C), (ebx));
                self.m.w32(ebp.wrapping_add(0x480), (ebx));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529F0F; continue; }
                pc = 0x529F00;
                continue;
            }
            0x529F00 => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529F0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529F0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529160, 0x529F0F);
                pc = 0x529F0F;
                continue;
            }
            0x529F0F => {
                self.m.w32(ebp.wrapping_add(0x474), (1));
                pc = 0x529F19;
                continue;
            }
            0x529F19 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x50;
                esp = esp.wrapping_add(0x50);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x529f30 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_529f30(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x529F30, 0);
        let mut pc = 0x529F30u32;
        loop {
            match pc {
            0x529F30 => {
                fl_a = esp; fl_b = 0x470;
                esp = esp.wrapping_sub(0x470);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x47C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x488));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(ecx.wrapping_add(0x4624));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 6;
                if fl_a == fl_b { pc = 0x529F5D; continue; }
                pc = 0x529F58;
                continue;
            }
            0x529F58 => {
                fl_a = eax; fl_b = 8;
                if fl_a != fl_b { pc = 0x529FAA; continue; }
                pc = 0x529F5D;
                continue;
            }
            0x529F5D => {
                fl_a = self.m.r32(esi.wrapping_add(0x474)); fl_b = eax;
                if fl_a == fl_b { pc = 0x529FAA; continue; }
                pc = 0x529F65;
                continue;
            }
            0x529F65 => {
                self.m.w32(esi.wrapping_add(0x474), (eax));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x529FA3; continue; }
                pc = 0x529F70;
                continue;
            }
            0x529F70 => {
                self.m.w32(esi.wrapping_add(0x484), (4));
                self.m.w32(esi.wrapping_add(0x47C), (ebx));
                self.m.w32(esi.wrapping_add(0x480), (ebx));
                eax = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x529FAA; continue; }
                pc = 0x529F92;
                continue;
            }
            0x529F92 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x75; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529FA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x529FA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x529FA1);
                pc = 0x529FAA;
                continue;
            }
            0x529FA3 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529FAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536270(&mut r) { self.gen_bt.push(0x529FAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x529FAA);
                pc = 0x529FAA;
                continue;
            }
            0x529FAA => {
                eax = self.m.r32(esi.wrapping_add(0x474));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x52A031; continue; }
                pc = 0x529FB5;
                continue;
            }
            0x529FB5 => {
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x52A031; continue; }
                pc = 0x529FBA;
                continue;
            }
            0x529FBA => {
                fl_a = eax; fl_b = 6;
                if fl_a == fl_b { pc = 0x52A031; continue; }
                pc = 0x529FBF;
                continue;
            }
            0x529FBF => {
                fl_a = eax; fl_b = 7;
                if fl_a == fl_b { pc = 0x52A031; continue; }
                pc = 0x529FC4;
                continue;
            }
            0x529FC4 => {
                fl_a = eax; fl_b = 9;
                if fl_a == fl_b { pc = 0x52A031; continue; }
                pc = 0x529FC9;
                continue;
            }
            0x529FC9 => {
                fl_a = self.m.r32(0x7A0860); fl_b = ebx;
                if fl_a == fl_b { pc = 0x529FE5; continue; }
                pc = 0x529FD1;
                continue;
            }
            0x529FD1 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x7258));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x725C));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x529FEE; continue; }
                pc = 0x529FE5;
                continue;
            }
            0x529FE5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x529FEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534910(&mut r) { self.gen_bt.push(0x529FEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x529FEB);
                let addo = 1;
                { let v = (self.m.r32(edi).wrapping_add(1)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                pc = 0x529FEE;
                continue;
            }
            0x529FEE => {
                edx = self.m.r32(0x7A0884);
                fl_a = self.m.r32(edx.wrapping_add(0x44)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52A031; continue; }
                pc = 0x529FF9;
                continue;
            }
            0x529FF9 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(eax.wrapping_add(0x8150)).wrapping_add(0xFFFF0000)); self.m.w32(eax.wrapping_add(0x8150), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x8150)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x8150));
                self.m.w32(eax.wrapping_add(0x8154), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x10000;
                { let v = (self.m.r32(eax.wrapping_add(0x8160)).wrapping_add(0x10000)); self.m.w32(eax.wrapping_add(0x8160), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x8160)); fl_b = addo;
                { let v = (self.m.r32(eax.wrapping_add(0x8164)).wrapping_add(ebx).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(eax.wrapping_add(0x8164), v); }
                pc = 0x52A031;
                continue;
            }
            0x52A031 => {
                eax = self.m.r32(esi.wrapping_add(0x484));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x52A056; continue; }
                pc = 0x52A03C;
                continue;
            }
            0x52A03C => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x52A04D; continue; }
                pc = 0x52A041;
                continue;
            }
            0x52A041 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x52A05D; continue; }
                pc = 0x52A046;
                continue;
            }
            0x52A046 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A04B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5365a0(&mut r) { self.gen_bt.push(0x52A04B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A04B);
                pc = 0x52A05D;
                continue;
            }
            0x52A04D => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A054);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536320(&mut r) { self.gen_bt.push(0x52A054); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A054);
                pc = 0x52A05D;
                continue;
            }
            0x52A056 => {
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A05D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536470(&mut r) { self.gen_bt.push(0x52A05D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A05D);
                pc = 0x52A05D;
                continue;
            }
            0x52A05D => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                edi = edi | 0xFFFFFFFF;
                fl_a = edi; fl_b = 0;
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF34C));
                if fl_a == fl_b { pc = 0x52A07D; continue; }
                pc = 0x52A077;
                continue;
            }
            0x52A077 => {
                self.m.w32(ecx.wrapping_add(0xF34C), (edi));
                pc = 0x52A07D;
                continue;
            }
            0x52A07D => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0xF34C));
                if fl_a == fl_b { pc = 0x52A096; continue; }
                pc = 0x52A08E;
                continue;
            }
            0x52A08E => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if fl_a != fl_b { pc = 0x52A0BD; continue; }
                pc = 0x52A096;
                continue;
            }
            0x52A096 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(esi.wrapping_add(0x404), (1));
                fl_a = self.m.r32(eax.wrapping_add(0x98B0)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x52A0BD; continue; }
                pc = 0x52A0AE;
                continue;
            }
            0x52A0AE => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A0BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A0BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A0BD);
                pc = 0x52A0BD;
                continue;
            }
            0x52A0BD => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF34C));
                if fl_a == fl_b { pc = 0x52A0DA; continue; }
                pc = 0x52A0D4;
                continue;
            }
            0x52A0D4 => {
                self.m.w32(ecx.wrapping_add(0xF34C), (edi));
                pc = 0x52A0DA;
                continue;
            }
            0x52A0DA => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0xF34C));
                if fl_a == fl_b { pc = 0x52A0F3; continue; }
                pc = 0x52A0EB;
                continue;
            }
            0x52A0EB => {
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if fl_a != fl_b { pc = 0x52A103; continue; }
                pc = 0x52A0F3;
                continue;
            }
            0x52A0F3 => {
                fl_a = self.m.r32(esi.wrapping_add(0xEC)); fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52A103; continue; }
                pc = 0x52A0FB;
                continue;
            }
            0x52A0FB => {
                self.m.w32(ebp, (ebx));
                self.m.w32(ebp.wrapping_add(4), (ebx));
                pc = 0x52A136;
                continue;
            }
            0x52A103 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x52A136; continue; }
                pc = 0x52A114;
                continue;
            }
            0x52A114 => {
                eax = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52A136; continue; }
                pc = 0x52A122;
                continue;
            }
            0x52A122 => {
                ecx = self.m.r32(esp.wrapping_add(0x488));
                fl_a = self.m.r32(ebp); fl_b = ecx;
                { let v = (self.m.r32(ebp).wrapping_sub(ecx)); self.m.w32(ebp, v); }
                edx = self.m.r32(esp.wrapping_add(0x48C));
                { let c = (fl_a < fl_b) as u32; let a = self.m.r32(ebp.wrapping_add(4)); let b = edx; fl_a = a; fl_b = b; fl_c = c; }
                self.m.w32(ebp.wrapping_add(4), (fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c)));
                pc = 0x52A136;
                continue;
            }
            0x52A136 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52A15D; continue; }
                pc = 0x52A144;
                continue;
            }
            0x52A144 => {
                ecx = self.m.r32(eax);
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x18));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A14D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A14D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A14D);
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A15D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A15D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A15D);
                pc = 0x52A15D;
                continue;
            }
            0x52A15D => {
                fl_a = self.m.r32(esi.wrapping_add(0x484)); fl_b = 4;
                if fl_a == fl_b { pc = 0x52A174; continue; }
                pc = 0x52A166;
                continue;
            }
            0x52A166 => {
                fl_a = self.m.r32(esi.wrapping_add(0x474)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52A7F2; continue; }
                pc = 0x52A172;
                continue;
            }
            0x52A172 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52A174;
                continue;
            }
            0x52A174 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A17F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c300(&mut r) { self.gen_bt.push(0x52A17F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A17F);
                edx = self.m.r32(esi.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A188);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_55c590(&mut r) { self.gen_bt.push(0x52A188); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A188);
                edi = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x52A408; continue; }
                pc = 0x52A19D;
                continue;
            }
            0x52A19D => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A1A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x52A1A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A1A2);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A1BD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A1BD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A1BD);
                ecx = self.m.r32(esi.wrapping_add(0x474));
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A70E0));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A1D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52A1D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A1D3);
                { let v = 0x70E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A1DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52A1DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A1DF);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ebp = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664DBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52A20A; continue; }
                pc = 0x52A1FE;
                continue;
            }
            0x52A1FE => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A205);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A205); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A205);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52A273;
                continue;
            }
            0x52A20A => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A21B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x52A21B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A21B);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52A237; continue; }
                pc = 0x52A227;
                continue;
            }
            0x52A227 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A22D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A22D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A22D);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A232);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x52A232); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A232);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x52A237;
                continue;
            }
            0x52A237 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x52A264; continue; }
                pc = 0x52A245;
                continue;
            }
            0x52A245 => {
                pc = 0x52A250;
                continue;
            }
            0x52A250 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52A250; continue; }
                pc = 0x52A264;
                continue;
            }
            0x52A264 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A270);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A270); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A270);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x52A273;
                continue;
            }
            0x52A273 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x7EF4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52A313; continue; }
                pc = 0x52A287;
                continue;
            }
            0x52A287 => {
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edi = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x652664; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52A2AB; continue; }
                pc = 0x52A29F;
                continue;
            }
            0x52A29F => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A2A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A2A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A2A6);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52A313;
                continue;
            }
            0x52A2AB => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A2BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x52A2BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A2BC);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52A2D8; continue; }
                pc = 0x52A2C8;
                continue;
            }
            0x52A2C8 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A2CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A2CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A2CE);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A2D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x52A2D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A2D3);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x52A2D8;
                continue;
            }
            0x52A2D8 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x52A304; continue; }
                pc = 0x52A2E6;
                continue;
            }
            0x52A2E6 => {
                pc = 0x52A2F0;
                continue;
            }
            0x52A2F0 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52A2F0; continue; }
                pc = 0x52A304;
                continue;
            }
            0x52A304 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A310);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A310); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A310);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x52A313;
                continue;
            }
            0x52A313 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A32B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A32B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A32B);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52A408; continue; }
                pc = 0x52A33B;
                continue;
            }
            0x52A33B => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xDB0C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52A408; continue; }
                pc = 0x52A351;
                continue;
            }
            0x52A351 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(esi.wrapping_add(0x40));
                edx = self.m.r32(edx.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A362);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A362); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A362);
                pc = 0x52A362;
                continue;
            }
            0x52A362 => {
                edx = self.m.r32(esp.wrapping_add(0x78));
                pc = 0x52A366;
                continue;
            }
            0x52A366 => {
                ebx = self.m.r32(esi.wrapping_add(0x40));
                fl_a = self.m.r32(ebx.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52A408; continue; }
                pc = 0x52A373;
                continue;
            }
            0x52A373 => {
                eax = self.m.r32(ebx.wrapping_add(0x14));
                ebp = self.m.r32(eax);
                edi = eax.wrapping_add(8);
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x52A408; continue; }
                pc = 0x52A383;
                continue;
            }
            0x52A383 => {
                fl_a = ebp; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x52A408; continue; }
                pc = 0x52A38B;
                continue;
            }
            0x52A38B => {
                fl_a = ebp; fl_b = 4;
                ebp = ebp.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x52A3AC; continue; }
                pc = 0x52A390;
                continue;
            }
            0x52A390 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x80);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A3A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52A3A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A3A2);
                edx = self.m.r32(esp.wrapping_add(0x84));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52A3AC;
                continue;
            }
            0x52A3AC => {
                edi = self.m.r32(edi);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A3B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541100(&mut r) { self.gen_bt.push(0x52A3B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A3B5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52A408; continue; }
                pc = 0x52A3B9;
                continue;
            }
            0x52A3B9 => {
                fl_a = edi; fl_b = 0x16;
                if fl_a != fl_b { pc = 0x52A3DE; continue; }
                pc = 0x52A3BE;
                continue;
            }
            0x52A3BE => {
                fl_a = edx; fl_b = 7;
                if fl_a == fl_b { pc = 0x52A408; continue; }
                pc = 0x52A3C3;
                continue;
            }
            0x52A3C3 => {
                fl_a = edx; fl_b = 9;
                if fl_a == fl_b { pc = 0x52A408; continue; }
                pc = 0x52A3C8;
                continue;
            }
            0x52A3C8 => {
                eax = self.m.r32(esi.wrapping_add(0x474));
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x52A3DE; continue; }
                pc = 0x52A3D2;
                continue;
            }
            0x52A3D2 => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52A366; continue; }
                pc = 0x52A3D6;
                continue;
            }
            0x52A3D6 => {
                self.m.w32(esi.wrapping_add(0x474), (edx));
                pc = 0x52A366;
                continue;
            }
            0x52A3DE => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x84);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A3ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_530f80(&mut r) { self.gen_bt.push(0x52A3ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A3ED);
                fl_a = edi; fl_b = 2;
                if fl_a != fl_b { pc = 0x52A362; continue; }
                pc = 0x52A3F6;
                continue;
            }
            0x52A3F6 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x5CC)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x5CC), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x5CC)); fl_b = addo;
                pc = 0x52A362;
                continue;
            }
            0x52A408 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xEF38)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x52A7F2; continue; }
                pc = 0x52A41F;
                continue;
            }
            0x52A41F => {
                eax = edx;
                fl_a = (((self.m.r8(eax.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x20), (ebp));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a <= fl_b { pc = 0x52A4C0; continue; }
                pc = 0x52A436;
                continue;
            }
            0x52A436 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w8(esp.wrapping_add(0x17), ((ecx & 0xFF)) as u8);
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(0x44C)) as u32);
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                ebx = eax.wrapping_add(0x450);
                pc = 0x52A456;
                continue;
            }
            0x52A456 => {
                eax = ebx.wrapping_add(6);
                edx = eax.wrapping_add(1);
                pc = 0x52A460;
                continue;
            }
            0x52A460 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52A460; continue; }
                pc = 0x52A469;
                continue;
            }
            0x52A469 => {
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = (((self.m.r8(esp.wrapping_add(0x17)) as u32)) & 0xFF); fl_b = (((ecx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x60), (eax));
                if fl_a == fl_b { pc = 0x52A4A3; continue; }
                pc = 0x52A475;
                continue;
            }
            0x52A475 => {
                ecx = (((self.m.r8(ebx) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52A4A3; continue; }
                pc = 0x52A47C;
                continue;
            }
            0x52A47C => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                edi = ecx.wrapping_add(1);
                pc = 0x52A490;
                continue;
            }
            0x52A490 => {
                edx = (edx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((edx & 0xFF) & (edx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52A490; continue; }
                pc = 0x52A499;
                continue;
            }
            0x52A499 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(3);
                self.m.w32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x60), (eax));
                pc = 0x52A4A3;
                continue;
            }
            0x52A4A3 => {
                eax = self.m.r32(esp.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x60));
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52A4B1; continue; }
                pc = 0x52A4AD;
                continue;
            }
            0x52A4AD => {
                self.m.w32(esp.wrapping_add(0x20), (eax));
                pc = 0x52A4B1;
                continue;
            }
            0x52A4B1 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                let addo = 0xBB8;
                ebx = ebx.wrapping_add(0xBB8);
                fl_a = ebx; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x1C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52A456; continue; }
                pc = 0x52A4C0;
                continue;
            }
            0x52A4C0 => {
                { let v = 0x71D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A4CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52A4CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A4CA);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664DC4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52A4EF; continue; }
                pc = 0x52A4E3;
                continue;
            }
            0x52A4E3 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A4EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A4EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A4EA);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52A553;
                continue;
            }
            0x52A4EF => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A500);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x52A500); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A500);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52A51C; continue; }
                pc = 0x52A50C;
                continue;
            }
            0x52A50C => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A512);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A512); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A512);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A517);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x52A517); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A517);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x52A51C;
                continue;
            }
            0x52A51C => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x52A544; continue; }
                pc = 0x52A52A;
                continue;
            }
            0x52A52A => {
                pc = 0x52A530;
                continue;
            }
            0x52A530 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52A530; continue; }
                pc = 0x52A544;
                continue;
            }
            0x52A544 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A550);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A550); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A550);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x52A553;
                continue;
            }
            0x52A553 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((eax & 0xFF)) & 0xFF);
                if fl_a <= fl_b { pc = 0x52A712; continue; }
                pc = 0x52A56A;
                continue;
            }
            0x52A56A => {
                ebp = 0x7EC0;
                ecx = esp.wrapping_add(0x60);
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                pc = 0x52A580;
                continue;
            }
            0x52A580 => {
                edi = self.m.r32(esi.wrapping_add(0x488));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A592);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x52A592); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A592);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1)));
                eax = eax.wrapping_sub(self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1))));
                edx = self.m.r32(esi.wrapping_add(0x488));
                { let v = 0x643F2B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = 0x664DCC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A5BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A5BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A5BE);
                edx = self.m.r32(esi.wrapping_add(0x488));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x18));
                { let v = 0x5D125A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A5DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f0a0(&mut r) { self.gen_bt.push(0x52A5DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A5DA);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1)));
                edx = esp.wrapping_add(0x30);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D125A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A5F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f0a0(&mut r) { self.gen_bt.push(0x52A5F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A5F2);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(0x18));
                let addo = self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1)));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(ebp.wrapping_mul(1))));
                fl_a = eax; fl_b = addo;
                ecx = esp.wrapping_add(0x50);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5D125A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A60E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f0a0(&mut r) { self.gen_bt.push(0x52A60E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A60E);
                edi = self.m.r32(esi.wrapping_add(0x488));
                ebx = self.m.r32(edi.wrapping_add(ebp.wrapping_mul(1)).wrapping_add(0x18));
                { let v = 0x721; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A622);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52A622); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A622);
                { let v = 0x720; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A630);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52A630); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A630);
                { let v = 0x71F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x28), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A63E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52A63E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A63E);
                { let v = 0x71E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A64C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52A64C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A64C);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = self.m.r32(edi.wrapping_add(0x24));
                edi = self.m.r32(edx.wrapping_add(0xEF38));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = esp.wrapping_add(0x58);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x58);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664DD4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52A68F; continue; }
                pc = 0x52A683;
                continue;
            }
            0x52A683 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A68A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A68A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A68A);
                let addo = 0x28;
                esp = esp.wrapping_add(0x28);
                fl_a = esp; fl_b = addo;
                pc = 0x52A6F3;
                continue;
            }
            0x52A68F => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A6A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x52A6A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A6A0);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x30;
                esp = esp.wrapping_add(0x30);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52A6BC; continue; }
                pc = 0x52A6AC;
                continue;
            }
            0x52A6AC => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A6B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A6B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A6B2);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A6B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x52A6B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A6B7);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x52A6BC;
                continue;
            }
            0x52A6BC => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x52A6E4; continue; }
                pc = 0x52A6CA;
                continue;
            }
            0x52A6CA => {
                pc = 0x52A6D0;
                continue;
            }
            0x52A6D0 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52A6D0; continue; }
                pc = 0x52A6E4;
                continue;
            }
            0x52A6E4 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A6F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A6F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A6F0);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x52A6F3;
                continue;
            }
            0x52A6F3 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (self.m.r8(edx.wrapping_add(0x44C)) as u32);
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 4;
                ebp = ebp.wrapping_add(4);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52A580; continue; }
                pc = 0x52A712;
                continue;
            }
            0x52A712 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A72A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A72A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A72A);
                esi = self.m.r32(esi.wrapping_add(0x488));
                edi = self.m.r32(esi.wrapping_add(0x8144));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x52A830; continue; }
                pc = 0x52A741;
                continue;
            }
            0x52A741 => {
                { let v = 0x722; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A74B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52A74B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A74B);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = self.m.r32(esi.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664DF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52A77D; continue; }
                pc = 0x52A764;
                continue;
            }
            0x52A764 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A76B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A76B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A76B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x470;
                esp = esp.wrapping_add(0x470);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52A77D => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A78E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x52A78E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A78E);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52A7AA; continue; }
                pc = 0x52A79A;
                continue;
            }
            0x52A79A => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A7A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A7A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A7A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A7A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x52A7A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A7A5);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x52A7AA;
                continue;
            }
            0x52A7AA => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x52A7D4; continue; }
                pc = 0x52A7B8;
                continue;
            }
            0x52A7B8 => {
                pc = 0x52A7C0;
                continue;
            }
            0x52A7C0 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52A7C0; continue; }
                pc = 0x52A7D4;
                continue;
            }
            0x52A7D4 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A7E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A7E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A7E0);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x470;
                esp = esp.wrapping_add(0x470);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52A7F2 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A7F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_537060(&mut r) { self.gen_bt.push(0x52A7F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x529F30, 0x52A7F9);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52A80C; continue; }
                pc = 0x52A7FD;
                continue;
            }
            0x52A7FD => {
                eax = (eax & !0xFF) | ((1) & 0xFF);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x470;
                esp = esp.wrapping_add(0x470);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52A80C => {
                esi = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(esp.wrapping_add(0x490));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x72DC));
                if fl_a != fl_b { pc = 0x52A830; continue; }
                pc = 0x52A821;
                continue;
            }
            0x52A821 => {
                ecx = self.m.r32(esp.wrapping_add(0x494));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x72D8));
                if fl_a == fl_b { pc = 0x52A7FD; continue; }
                pc = 0x52A830;
                continue;
            }
            0x52A830 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x470;
                esp = esp.wrapping_add(0x470);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52a840 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52a840(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52A840, 0);
        let mut pc = 0x52A840u32;
        loop {
            match pc {
            0x52A840 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(ebx.wrapping_add(0xA0));
                eax = eax | self.m.r32(ebx.wrapping_add(0xA4));
                fl_a = eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x52A904; continue; }
                pc = 0x52A85B;
                continue;
            }
            0x52A85B => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52A875; continue; }
                pc = 0x52A866;
                continue;
            }
            0x52A866 => {
                ecx = self.m.r32(ebx.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52A88C; continue; }
                pc = 0x52A875;
                continue;
            }
            0x52A875 => {
                eax = self.m.r32(ebx.wrapping_add(0x488));
                edx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x72DC));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0xD988));
                if fl_a != fl_b { pc = 0x52A893; continue; }
                pc = 0x52A88C;
                continue;
            }
            0x52A88C => {
                ebp = 3;
                pc = 0x52A898;
                continue;
            }
            0x52A893 => {
                ebp = 0xA;
                pc = 0x52A898;
                continue;
            }
            0x52A898 => {
                eax = self.m.r32(0x7A0884);
                ecx = self.m.r32(eax.wrapping_add(0x90));
                ecx = ecx | self.m.r32(eax.wrapping_add(0x94));
                fl_a = ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x52A8C0; continue; }
                pc = 0x52A8AB;
                continue;
            }
            0x52A8AB => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A39C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A8B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A8B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A840, 0x52A8B6);
                esi = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x52A8D0;
                continue;
            }
            0x52A8C0 => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A8C6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A8C6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A840, 0x52A8C6);
                esi = eax;
                esi = esi.wrapping_mul(0x3E8);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52A8D0;
                continue;
            }
            0x52A8D0 => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A8E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db610(&mut r) { self.gen_bt.push(0x52A8E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A840, 0x52A8E2);
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0xA0));
                esi = esi.wrapping_sub(self.m.r32(ebx.wrapping_add(0xA0)));
                { let c = (fl_a < fl_b) as u32; let a = edi; let b = self.m.r32(ebx.wrapping_add(0xA4)); fl_a = a; fl_b = b; fl_c = c; }
                edi = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                fl_a = edi; fl_b = edx;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a < fl_b { pc = 0x52A904; continue; }
                pc = 0x52A8F4;
                continue;
            }
            0x52A8F4 => {
                if fl_a > fl_b { pc = 0x52A8FA; continue; }
                pc = 0x52A8F6;
                continue;
            }
            0x52A8F6 => {
                fl_a = esi; fl_b = eax;
                if fl_a <= fl_b { pc = 0x52A904; continue; }
                pc = 0x52A8FA;
                continue;
            }
            0x52A8FA => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((0) & 0xFF);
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
            0x52A904 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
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

    /// WA 0x52a910 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52a910(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52A910, 0);
        let mut pc = 0x52A910u32;
        loop {
            match pc {
            0x52A910 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(8));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A924);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A924); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A910, 0x52A924);
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52A93A; continue; }
                pc = 0x52A933;
                continue;
            }
            0x52A933 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A93A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52caf0(&mut r) { self.gen_bt.push(0x52A93A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A910, 0x52A93A);
                pc = 0x52A93A;
                continue;
            }
            0x52A93A => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x4624));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A94B;
                continue;
            }
            0x52A94B => {
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A950;
                continue;
            }
            0x52A950 => {
                fl_a = eax; fl_b = 6;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A955;
                continue;
            }
            0x52A955 => {
                fl_a = eax; fl_b = 7;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A95A;
                continue;
            }
            0x52A95A => {
                fl_a = eax; fl_b = 9;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A95F;
                continue;
            }
            0x52A95F => {
                eax = self.m.r32(esi.wrapping_add(0x474));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A96A;
                continue;
            }
            0x52A96A => {
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A96F;
                continue;
            }
            0x52A96F => {
                fl_a = eax; fl_b = 6;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A974;
                continue;
            }
            0x52A974 => {
                fl_a = eax; fl_b = 7;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A979;
                continue;
            }
            0x52A979 => {
                fl_a = eax; fl_b = 9;
                if fl_a == fl_b { pc = 0x52A9AF; continue; }
                pc = 0x52A97E;
                continue;
            }
            0x52A97E => {
                fl_a = self.m.r32(0x7A0860); fl_b = 0;
                if fl_a == fl_b { pc = 0x52A997; continue; }
                pc = 0x52A987;
                continue;
            }
            0x52A987 => {
                eax = ecx;
                edx = self.m.r32(eax.wrapping_add(0x7258));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x725C));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x52A9AF; continue; }
                pc = 0x52A997;
                continue;
            }
            0x52A997 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A99E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5344b0(&mut r) { self.gen_bt.push(0x52A99E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A910, 0x52A99E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52A9AF; continue; }
                pc = 0x52A9A2;
                continue;
            }
            0x52A9A2 => {
                esi = self.m.r32(esi.wrapping_add(0x488));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x77D4)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x77D4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x77D4)); fl_b = addo;
                pc = 0x52A9AF;
                continue;
            }
            0x52A9AF => {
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

    /// WA 0x52a9c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52a9c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52A9C0, 0);
        let mut pc = 0x52A9C0u32;
        loop {
            match pc {
            0x52A9C0 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (edi));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = 0x84; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52A9E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52A9E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A9C0, 0x52A9E0);
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52AA2F; continue; }
                pc = 0x52A9EF;
                continue;
            }
            0x52A9EF => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52AA2F; continue; }
                pc = 0x52A9F8;
                continue;
            }
            0x52A9F8 => {
                eax = self.m.r32(esi.wrapping_add(0xEC));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52AA0A; continue; }
                pc = 0x52AA02;
                continue;
            }
            0x52AA02 => {
                edx = self.m.r32(esi.wrapping_add(0x40));
                self.m.w32(esp, (edx));
                pc = 0x52AA11;
                continue;
            }
            0x52AA0A => {
                self.m.w32(esp, (0));
                pc = 0x52AA11;
                continue;
            }
            0x52AA11 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = esp;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0xC), (edi));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = 0x83; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AA2F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52AA2F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A9C0, 0x52AA2F);
                pc = 0x52AA2F;
                continue;
            }
            0x52AA2F => {
                fl_a = self.m.r32(esi.wrapping_add(0xEC)); fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x410));
                edx = self.m.r32(esp.wrapping_add(0x414));
                eax = self.m.r32(esp.wrapping_add(0x418));
                self.m.w32(esp, (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x41C));
                self.m.w32(esp.wrapping_add(4), (edx));
                self.m.w32(esp.wrapping_add(8), (eax));
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52AA73; continue; }
                pc = 0x52AA63;
                continue;
            }
            0x52AA63 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AA6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_537060(&mut r) { self.gen_bt.push(0x52AA6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A9C0, 0x52AA6A);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esp.wrapping_add(0x10), (1) as u8);
                if fl_a == 0 { pc = 0x52AA78; continue; }
                pc = 0x52AA73;
                continue;
            }
            0x52AA73 => {
                self.m.w8(esp.wrapping_add(0x10), (0) as u8);
                pc = 0x52AA78;
                continue;
            }
            0x52AA78 => {
                ecx = self.m.r32(esi.wrapping_add(8));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x18; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x82; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AA8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52AA8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A9C0, 0x52AA8E);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AA95);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52caf0(&mut r) { self.gen_bt.push(0x52AA95); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52A9C0, 0x52AA95);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52aaa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52aaa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52AAA0, 0);
        let mut pc = 0x52AAA0u32;
        loop {
            match pc {
            0x52AAA0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xF398));
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x40C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = esi.wrapping_add(0x3FC);
                edi = edi & 0x10000;
                fl_a = edi; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AADE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_534bc0(&mut r) { self.gen_bt.push(0x52AADE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AAA0, 0x52AADE);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52AAEC; continue; }
                pc = 0x52AAE2;
                continue;
            }
            0x52AAE2 => {
                self.m.w32(esi.wrapping_add(0x3F0), (1));
                pc = 0x52AAEC;
                continue;
            }
            0x52AAEC => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(0x77D8)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(0x77D8), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x77D8)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x450));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52AB16; continue; }
                pc = 0x52AB02;
                continue;
            }
            0x52AB02 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(esi.wrapping_add(0x450), (eax));
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x52AB16; continue; }
                pc = 0x52AB0C;
                continue;
            }
            0x52AB0C => {
                self.m.w32(esi.wrapping_add(0x450), (0));
                pc = 0x52AB16;
                continue;
            }
            0x52AB16 => {
                fl_a = self.m.r32(esi.wrapping_add(0x40C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52AB38; continue; }
                pc = 0x52AB1F;
                continue;
            }
            0x52AB1F => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x414)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52AB38; continue; }
                pc = 0x52AB28;
                continue;
            }
            0x52AB28 => {
                fl_a = self.m.r32(esi.wrapping_add(0x450)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52AB38; continue; }
                pc = 0x52AB31;
                continue;
            }
            0x52AB31 => {
                ebx = 0x10000;
                pc = 0x52AB3A;
                continue;
            }
            0x52AB38 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52AB3A;
                continue;
            }
            0x52AB3A => {
                ebp = self.m.r32(esi.wrapping_add(0x454));
                edi = self.m.r32(esp.wrapping_add(0x1C));
                ecx = ebx;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                eax = ecx;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x20)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52AB60; continue; }
                pc = 0x52AB5E;
                continue;
            }
            0x52AB5E => {
                edi = eax;
                pc = 0x52AB60;
                continue;
            }
            0x52AB60 => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52AB7B; continue; }
                pc = 0x52AB6B;
                continue;
            }
            0x52AB6B => {
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52AB71; continue; }
                pc = 0x52AB6F;
                continue;
            }
            0x52AB6F => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                pc = 0x52AB71;
                continue;
            }
            0x52AB71 => {
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x454), (ebp));
                pc = 0x52AB81;
                continue;
            }
            0x52AB7B => {
                self.m.w32(esi.wrapping_add(0x454), (ebx));
                pc = 0x52AB81;
                continue;
            }
            0x52AB81 => {
                ebp = self.m.r32(esi.wrapping_add(0x27C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x278)); fl_b = 0x64;
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                eax = (eax & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0x10000;
                fl_a = eax; fl_b = 0;
                edi = eax;
                ecx = edi;
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                eax = ecx;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x20)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52ABBD; continue; }
                pc = 0x52ABBB;
                continue;
            }
            0x52ABBB => {
                ebx = eax;
                pc = 0x52ABBD;
                continue;
            }
            0x52ABBD => {
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52ABDD; continue; }
                pc = 0x52ABC8;
                continue;
            }
            0x52ABC8 => {
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52ABCE; continue; }
                pc = 0x52ABCC;
                continue;
            }
            0x52ABCC => {
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                pc = 0x52ABCE;
                continue;
            }
            0x52ABCE => {
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x27C), (ebp));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52ABDD => {
                self.m.w32(esi.wrapping_add(0x27C), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52abf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52abf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52ABF0, 0);
        let mut pc = 0x52ABF0u32;
        loop {
            match pc {
            0x52ABF0 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xF398)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                if fl_a != fl_b { pc = 0x52AC8E; continue; }
                pc = 0x52AC0B;
                continue;
            }
            0x52AC0B => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52AC8E; continue; }
                pc = 0x52AC14;
                continue;
            }
            0x52AC14 => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52AC8E; continue; }
                pc = 0x52AC22;
                continue;
            }
            0x52AC22 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x52AC8A; continue; }
                pc = 0x52AC26;
                continue;
            }
            0x52AC26 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x408));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x400));
                ecx = ebx;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52AC88; continue; }
                pc = 0x52AC3C;
                continue;
            }
            0x52AC3C => {
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 2;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_mul(ebp);
                eax = edx;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52AC76; continue; }
                pc = 0x52AC60;
                continue;
            }
            0x52AC60 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x400), (ebx));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x404), (1));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52AC76 => {
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x400), (edi));
                self.m.w32(esi.wrapping_add(0x404), (1));
                pc = 0x52AC88;
                continue;
            }
            0x52AC88 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x52AC8A;
                continue;
            }
            0x52AC8A => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52AC8E => {
                eax = self.m.r32(esi.wrapping_add(0x408));
                fl_a = self.m.r32(esi.wrapping_add(0x400)); fl_b = eax;
                if fl_a == fl_b { pc = 0x52AC8A; continue; }
                pc = 0x52AC9C;
                continue;
            }
            0x52AC9C => {
                self.m.w32(esi.wrapping_add(0x400), (eax));
                self.m.w32(esi.wrapping_add(0x404), (1));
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

    /// WA 0x52acb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52acb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52ACB0, 0);
        let mut pc = 0x52ACB0u32;
        loop {
            match pc {
            0x52ACB0 => {
                fl_a = esp; fl_b = 0x24C;
                esp = esp.wrapping_sub(0x24C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x258));
                fl_a = (((self.m.r8(ebp.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(0xF3A4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = esp.wrapping_add(0x28);
                if fl_a != fl_b { pc = 0x52AD16; continue; }
                pc = 0x52ACDD;
                continue;
            }
            0x52ACDD => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x52AD16; continue; }
                pc = 0x52ACE1;
                continue;
            }
            0x52ACE1 => {
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52AD16; continue; }
                pc = 0x52ACE6;
                continue;
            }
            0x52ACE6 => {
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52ACF0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2902(&mut r) { self.gen_bt.push(0x52ACF0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52ACF0);
                eax = esp.wrapping_add(0x24);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52ACFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d28de(&mut r) { self.gen_bt.push(0x52ACFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52ACFD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                { let v = 0x230; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AD0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d6530(&mut r) { self.gen_bt.push(0x52AD0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AD0F);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                ebx = esp.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x28);
                pc = 0x52AD16;
                continue;
            }
            0x52AD16 => {
                eax = self.m.r32(esp.wrapping_add(0x268));
                esi = esp.wrapping_add(0x258);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                edx = esi.wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AD31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x52AD31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AD31);
                self.m.w8(esi.wrapping_add(ebx.wrapping_mul(1)).wrapping_sub(1), (0) as u8);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF360)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52AD68; continue; }
                pc = 0x52AD4B;
                continue;
            }
            0x52AD4B => {
                fl_a = self.m.r32(esp.wrapping_add(0x26C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52AD68; continue; }
                pc = 0x52AD55;
                continue;
            }
            0x52AD55 => {
                fl_a = self.m.r32(eax.wrapping_add(0x28)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52AD68; continue; }
                pc = 0x52AD5B;
                continue;
            }
            0x52AD5B => {
                eax = self.m.r32(eax.wrapping_add(0x28));
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AD68);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52AD68); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AD68);
                pc = 0x52AD68;
                continue;
            }
            0x52AD68 => {
                edi = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52AE3F; continue; }
                pc = 0x52AD7E;
                continue;
            }
            0x52AD7E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AD83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x52AD83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AD83);
                fl_a = self.m.r32(esp.wrapping_add(0x26C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52ADAB; continue; }
                pc = 0x52AD8D;
                continue;
            }
            0x52AD8D => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(eax.wrapping_add(0xEF38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664DF8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52ADA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52ADA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52ADA8);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x52ADAB;
                continue;
            }
            0x52ADAB => {
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = self.m.r32(ebp.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x24));
                esi = self.m.r32(eax.wrapping_add(0xEF38));
                if fl_a != fl_b { pc = 0x52ADC7; continue; }
                pc = 0x52ADC3;
                continue;
            }
            0x52ADC3 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52AE1B;
                continue;
            }
            0x52ADC7 => {
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52ADD7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x52ADD7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52ADD7);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52ADF3; continue; }
                pc = 0x52ADE3;
                continue;
            }
            0x52ADE3 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52ADE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52ADE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52ADE9);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52ADEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x52ADEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52ADEE);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x52ADF3;
                continue;
            }
            0x52ADF3 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x52AE15; continue; }
                pc = 0x52AE01;
                continue;
            }
            0x52AE01 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52AE01; continue; }
                pc = 0x52AE15;
                continue;
            }
            0x52AE15 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52AE1B;
                continue;
            }
            0x52AE1B => {
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AE21);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52AE21); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AE21);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xEF38));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x6492D4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AE3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52AE3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AE3C);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x52AE3F;
                continue;
            }
            0x52AE3F => {
                eax = self.m.r32(ebp.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52AF5F; continue; }
                pc = 0x52AE52;
                continue;
            }
            0x52AE52 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x28)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edi = esp.wrapping_add(0x28);
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a == fl_b { pc = 0x52AF5F; continue; }
                pc = 0x52AE69;
                continue;
            }
            0x52AE69 => {
                ebx = self.m.r32(esp.wrapping_add(0x264));
                ebx = ebx | 0x10000;
                fl_a = ebx; fl_b = 0;
                pc = 0x52AE80;
                continue;
            }
            0x52AE80 => {
                esi = self.m.r32(ebp.wrapping_add(0x18));
                edx = self.m.r32(esi.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x2B0));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                eax = self.m.r32(esi.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AEAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6910(&mut r) { self.gen_bt.push(0x52AEAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AEAC);
                ecx = self.m.r32(ebp.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x7328));
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ebp.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x2B0));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_add(0x2B0)));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AED6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f66e0(&mut r) { self.gen_bt.push(0x52AED6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AED6);
                eax = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(ebp.wrapping_add(0x2B0));
                eax = eax.wrapping_sub(self.m.r32(ebp.wrapping_add(0x2B0)));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AF09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52AF09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AF09);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52AF5F; continue; }
                pc = 0x52AF0D;
                continue;
            }
            0x52AF0D => {
                ecx = self.m.r32(ebp.wrapping_add(0x2B0));
                fl_a = self.m.r32(ebp.wrapping_add(0x400)); fl_b = ecx;
                { let v = (self.m.r32(ebp.wrapping_add(0x400)).wrapping_sub(ecx)); self.m.w32(ebp.wrapping_add(0x400), v); }
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x52AF25; continue; }
                pc = 0x52AF1B;
                continue;
            }
            0x52AF1B => {
                self.m.w32(ebp.wrapping_add(0x400), (0));
                pc = 0x52AF25;
                continue;
            }
            0x52AF25 => {
                edx = self.m.r32(ebp.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(4));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x26C));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x24));
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AF4B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52AF4B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52ACB0, 0x52AF4B);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = eax.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                fl_a = (((self.m.r8(edi) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52AE80; continue; }
                pc = 0x52AF5F;
                continue;
            }
            0x52AF5F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24C;
                esp = esp.wrapping_add(0x24C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52af70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52af70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52AF70, 0);
        let mut pc = 0x52AF70u32;
        loop {
            match pc {
            0x52AF70 => {
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x41C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52AFAC; continue; }
                pc = 0x52AF86;
                continue;
            }
            0x52AF86 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx) as u32);
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52AFAC; continue; }
                pc = 0x52AF96;
                continue;
            }
            0x52AF96 => {
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2B4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52AFDF; continue; }
                pc = 0x52AFA0;
                continue;
            }
            0x52AFA0 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52AFAC => {
                fl_a = esi; fl_b = 0xC;
                if fl_a != fl_b { pc = 0x52AFC5; continue; }
                pc = 0x52AFB1;
                continue;
            }
            0x52AFB1 => {
                eax = self.m.r32(esp.wrapping_add(0x424));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64D5C0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52AFD7;
                continue;
            }
            0x52AFC5 => {
                edx = self.m.r32(esp.wrapping_add(0x424));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52AFD7;
                continue;
            }
            0x52AFD7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52AFDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52AFDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52AFDC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52AFDF;
                continue;
            }
            0x52AFDF => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52B0B1; continue; }
                pc = 0x52AFEC;
                continue;
            }
            0x52AFEC => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = esi; fl_b = eax;
                if fl_a == fl_b { pc = 0x52B0A8; continue; }
                pc = 0x52B004;
                continue;
            }
            0x52B004 => {
                let tgt = self.m.r32(0x61A384);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B00A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52B00A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B00A);
                ecx = eax;
                eax = 0x10624DD3;
                { let p = (eax as u64) * (ecx as u64); eax = p as u32; edx = (p >> 32) as u32; fl_a = (edx != 0) as u32; fl_b = 0; }
                fl_c = (edx >> (6 - 1)) & 1;
                edx = (edx >> (6 & 31));
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2E8)); fl_b = edx;
                if fl_a == fl_b { pc = 0x52B031; continue; }
                pc = 0x52B01F;
                continue;
            }
            0x52B01F => {
                self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2E8), (edx));
                self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x31C), (0));
                pc = 0x52B031;
                continue;
            }
            0x52B031 => {
                ebx = 1;
                let addo = ebx;
                { let v = (self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x31C)).wrapping_add(ebx)); self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x31C), v); }
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x31C)); fl_b = addo;
                edx = 5;
                fl_a = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x31C)); fl_b = edx;
                if fl_a != fl_b { pc = 0x52B0A8; continue; }
                pc = 0x52B04B;
                continue;
            }
            0x52B04B => {
                self.m.w32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2B4), (0));
                ecx = self.m.r32(edi.wrapping_add(0x488));
                self.m.w32(edi.wrapping_add(0x3F0), (ebx));
                eax = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x3BC));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                esi = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((esi as u64) >> (32 - 4)) as u32 & 1;
                esi = esi.wrapping_shl(4 & 31);
                fl_a = esi; fl_b = 0;
                ecx = ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x6DA;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B08A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978f0(&mut r) { self.gen_bt.push(0x52B08A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B08A);
                edx = self.m.r32(edi.wrapping_add(0x298));
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B09C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52B09C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B09C);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B0A8 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52B103; continue; }
                pc = 0x52B0B1;
                continue;
            }
            0x52B0B1 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52B103; continue; }
                pc = 0x52B0B5;
                continue;
            }
            0x52B0B5 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx) as u32);
                fl_a = ebp; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52B103; continue; }
                pc = 0x52B0C5;
                continue;
            }
            0x52B0C5 => {
                ebx = self.m.r32(edi.wrapping_add(0x288));
                eax = ecx;
                ecx = self.m.r32(esp.wrapping_add(0x424));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_add(ebp.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                eax = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = 0x664E08; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B0FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B0FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B0FB);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B103 => {
                eax = self.m.r32(esp.wrapping_add(0x41C));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52B3B6; continue; }
                pc = 0x52B112;
                continue;
            }
            0x52B112 => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ebx = (self.m.r8(edx) as u32);
                fl_a = eax; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52B3B6; continue; }
                pc = 0x52B12A;
                continue;
            }
            0x52B12A => {
                fl_a = ebp; fl_b = 0xFFFFFFFE;
                if fl_a != fl_b { pc = 0x52B19A; continue; }
                pc = 0x52B12F;
                continue;
            }
            0x52B12F => {
                fl_a = eax; fl_b = esi;
                ebx = self.m.r32(edi.wrapping_add(0x294));
                if fl_a != fl_b { pc = 0x52B163; continue; }
                pc = 0x52B139;
                continue;
            }
            0x52B139 => {
                eax = self.m.r32(esp.wrapping_add(0x424));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                edx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = 0x6618A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B15B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B15B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B15B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B163 => {
                ecx = edx;
                edx = self.m.r32(esp.wrapping_add(0x424));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = 0x664E1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B192);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B192); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B192);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B19A => {
                ecx = ebp.wrapping_sub(0x10);
                fl_a = ecx; fl_b = 6;
                if fl_a >= fl_b { pc = 0x52B2A9; continue; }
                pc = 0x52B1A6;
                continue;
            }
            0x52B1A6 => {
                let addo = 0xFFFFFFF0;
                ebp = ebp.wrapping_add(0xFFFFFFF0);
                fl_a = ebp; fl_b = addo;
                fl_a = ebp; fl_b = 5;
                if fl_a > fl_b { pc = 0x52B1E5; continue; }
                pc = 0x52B1AE;
                continue;
            }
            0x52B1AE => {
                pc = self.m.r32(ebp.wrapping_mul(4).wrapping_add(0x52B434));
                continue;
            }
            0x52B1B5 => {
                ebx = self.m.r32(edi.wrapping_add(0x298));
                pc = 0x52B1EB;
                continue;
            }
            0x52B1BD => {
                ebx = self.m.r32(edi.wrapping_add(0x28C));
                pc = 0x52B1EB;
                continue;
            }
            0x52B1C5 => {
                ebx = self.m.r32(edi.wrapping_add(0x294));
                pc = 0x52B1EB;
                continue;
            }
            0x52B1CD => {
                ebx = self.m.r32(edi.wrapping_add(0x290));
                pc = 0x52B1EB;
                continue;
            }
            0x52B1D5 => {
                ebx = self.m.r32(edi.wrapping_add(0x288));
                pc = 0x52B1EB;
                continue;
            }
            0x52B1DD => {
                ebx = self.m.r32(edi.wrapping_add(0x29C));
                pc = 0x52B1EB;
                continue;
            }
            0x52B1E5 => {
                ebx = self.m.r32(edi.wrapping_add(0x280));
                pc = 0x52B1EB;
                continue;
            }
            0x52B1EB => {
                edx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                ecx = 1;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = ebp;
                ebp = self.m.r32(esp.wrapping_add(0x14));
                ebp = ebp.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = ebp; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x350)) & ebp; fl_b = 0;
                if fl_a != 0 { pc = 0x52B239; continue; }
                pc = 0x52B20C;
                continue;
            }
            0x52B20C => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52B239; continue; }
                pc = 0x52B215;
                continue;
            }
            0x52B215 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6B9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B229);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x52B229); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B229);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52B412;
                continue;
            }
            0x52B239 => {
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x52B26B; continue; }
                pc = 0x52B23D;
                continue;
            }
            0x52B23D => {
                ecx = self.m.r32(esp.wrapping_add(0x424));
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((edx as u64) >> (32 - 4)) as u32 & 1;
                edx = edx.wrapping_shl(4 & 31);
                fl_a = edx; fl_b = 0;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = 0x664E28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B263);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B263); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B263);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B26B => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x424));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = 0x664E34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B2A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B2A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B2A1);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B2A9 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52B2ED; continue; }
                pc = 0x52B2AD;
                continue;
            }
            0x52B2AD => {
                fl_a = ebp; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52B2ED; continue; }
                pc = 0x52B2B1;
                continue;
            }
            0x52B2B1 => {
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = esi; fl_b = ecx;
                if fl_a != fl_b { pc = 0x52B2ED; continue; }
                pc = 0x52B2BC;
                continue;
            }
            0x52B2BC => {
                eax = self.m.r32(esp.wrapping_add(0x424));
                ebx = self.m.r32(edi.wrapping_add(0x284));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(ebp.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                edx = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = 0x664E4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B2E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B2E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B2E5);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B2ED => {
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ebp; fl_b = ecx;
                if fl_a != fl_b { pc = 0x52B33B; continue; }
                pc = 0x52B2F8;
                continue;
            }
            0x52B2F8 => {
                ecx = self.m.r32(esp.wrapping_add(0x424));
                ebx = self.m.r32(edi.wrapping_add(0x28C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = 0x664E54; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B320);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B320); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B320);
                eax = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(eax);
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x20));
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B336);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52B336); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B336);
                pc = 0x52B41A;
                continue;
            }
            0x52B33B => {
                fl_a = ebp & ebp; fl_b = 0;
                ebx = self.m.r32(edi.wrapping_add(0x280));
                if (fl_a as i32) < 0 { pc = 0x52B34D; continue; }
                pc = 0x52B345;
                continue;
            }
            0x52B345 => {
                fl_a = esi; fl_b = ecx;
                if fl_a != fl_b { pc = 0x52B428; continue; }
                pc = 0x52B34D;
                continue;
            }
            0x52B34D => {
                fl_a = eax; fl_b = esi;
                if fl_a != fl_b { pc = 0x52B37B; continue; }
                pc = 0x52B351;
                continue;
            }
            0x52B351 => {
                ecx = self.m.r32(esp.wrapping_add(0x424));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = 0x664E5C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B373);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B373); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B373);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B37B => {
                ecx = self.m.r32(edi.wrapping_add(0x488));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(esp.wrapping_add(0x424));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x24);
                { let v = 0x664E64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B3B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B3B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B3B1);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B3B6 => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x490)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ebx = self.m.r32(edi.wrapping_add(0x290));
                if fl_a == fl_b { pc = 0x52B400; continue; }
                pc = 0x52B3C5;
                continue;
            }
            0x52B3C5 => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52B400; continue; }
                pc = 0x52B3C9;
                continue;
            }
            0x52B3C9 => {
                eax = self.m.r32(edi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x24));
                ecx = (self.m.r8(eax) as u32);
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52B400; continue; }
                pc = 0x52B3D9;
                continue;
            }
            0x52B3D9 => {
                edx = self.m.r32(esp.wrapping_add(0x424));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(esi.wrapping_mul(4));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                edx = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = 0x664E14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B3FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B3FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B3FB);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B400 => {
                ecx = self.m.r32(esp.wrapping_add(0x424));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E00; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52B412;
                continue;
            }
            0x52B412 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B417);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52B417); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B417);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52B41A;
                continue;
            }
            0x52B41A => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B428);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52B428); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52AF70, 0x52B428);
                pc = 0x52B428;
                continue;
            }
            0x52B428 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40C;
                esp = esp.wrapping_add(0x40C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52b450 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52b450(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52B450, 0);
        let mut pc = 0x52B450u32;
        loop {
            match pc {
            0x52B450 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x420));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = ebp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x52B47A; continue; }
                pc = 0x52B468;
                continue;
            }
            0x52B468 => {
                eax = ebp.wrapping_add(1);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B478 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52B47A;
                continue;
            }
            0x52B47A => {
                eax = self.m.r32(ebx.wrapping_add(0x14));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x52B4B9; continue; }
                pc = 0x52B481;
                continue;
            }
            0x52B481 => {
                edi = self.m.r32(eax);
                esi = eax.wrapping_add(8);
                fl_a = esi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                if fl_a == fl_b { pc = 0x52B4BD; continue; }
                pc = 0x52B48E;
                continue;
            }
            0x52B48E => {
                fl_a = edi; fl_b = 0x40C;
                if fl_a > fl_b { pc = 0x52B4BD; continue; }
                pc = 0x52B496;
                continue;
            }
            0x52B496 => {
                fl_a = edi; fl_b = 4;
                edi = edi.wrapping_sub(4);
                self.m.w32(esp.wrapping_add(0x10), (edi));
                if fl_a == fl_b { pc = 0x52B4B1; continue; }
                pc = 0x52B49F;
                continue;
            }
            0x52B49F => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B4AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52B4AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B450, 0x52B4AE);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52B4B1;
                continue;
            }
            0x52B4B1 => {
                edx = self.m.r32(esi);
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x52B4BD;
                continue;
            }
            0x52B4B9 => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x52B4BD;
                continue;
            }
            0x52B4BD => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0xF;
                if fl_a != fl_b { pc = 0x52B5DC; continue; }
                pc = 0x52B4C8;
                continue;
            }
            0x52B4C8 => {
                eax = self.m.r32(ebx.wrapping_add(0x14));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x52B4ED; continue; }
                pc = 0x52B4CF;
                continue;
            }
            0x52B4CF => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax; fl_b = ebp;
                self.m.w32(ebx.wrapping_add(0x14), (eax));
                if fl_a != fl_b { pc = 0x52B4E4; continue; }
                pc = 0x52B4D9;
                continue;
            }
            0x52B4D9 => {
                self.m.w32(ebx.wrapping_add(0x10), (ebp));
                self.m.w32(ebx.wrapping_add(0xC), (ebp));
                self.m.w32(ebx.wrapping_add(8), (ebp));
                pc = 0x52B4E9;
                continue;
            }
            0x52B4E4 => {
                fl_a = eax; fl_b = self.m.r32(ebx);
                eax = eax.wrapping_sub(self.m.r32(ebx));
                self.m.w32(ebx.wrapping_add(0xC), (eax));
                pc = 0x52B4E9;
                continue;
            }
            0x52B4E9 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0x18)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0x18), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = addo;
                pc = 0x52B4ED;
                continue;
            }
            0x52B4ED => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52B527; continue; }
                pc = 0x52B4F5;
                continue;
            }
            0x52B4F5 => {
                fl_a = eax; fl_b = 0xFFFFFFFE;
                if fl_a == fl_b { pc = 0x52B527; continue; }
                pc = 0x52B4FA;
                continue;
            }
            0x52B4FA => {
                fl_a = eax; fl_b = 0x10;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52B504; continue; }
                pc = 0x52B4FF;
                continue;
            }
            0x52B4FF => {
                fl_a = eax; fl_b = 0x16;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52B527; continue; }
                pc = 0x52B504;
                continue;
            }
            0x52B504 => {
                esi = self.m.r32(esp.wrapping_add(0x424));
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x18));
                if fl_a == fl_b { pc = 0x52B52E; continue; }
                pc = 0x52B521;
                continue;
            }
            0x52B521 => {
                fl_a = ecx; fl_b = eax;
                if fl_a == fl_b { pc = 0x52B52E; continue; }
                pc = 0x52B525;
                continue;
            }
            0x52B525 => {
                pc = 0x52B533;
                continue;
            }
            0x52B527 => {
                esi = self.m.r32(esp.wrapping_add(0x424));
                pc = 0x52B52E;
                continue;
            }
            0x52B52E => {
                ebp = 1;
                pc = 0x52B533;
                continue;
            }
            0x52B533 => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x491)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x52B58B; continue; }
                pc = 0x52B53C;
                continue;
            }
            0x52B53C => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52B58B; continue; }
                pc = 0x52B54B;
                continue;
            }
            0x52B54B => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x52B58B; continue; }
                pc = 0x52B54F;
                continue;
            }
            0x52B54F => {
                eax = self.m.r32(esi.wrapping_add(0x50));
                esi = edi.wrapping_add(3);
                esi = esi & 0xFFFFFFFC;
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B560);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52B560); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B450, 0x52B560);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52B580; continue; }
                pc = 0x52B564;
                continue;
            }
            0x52B564 => {
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(eax, (0xF));
                if fl_a == 0 { pc = 0x52B580; continue; }
                pc = 0x52B56E;
                continue;
            }
            0x52B56E => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B57D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52B57D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B450, 0x52B57D);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52B580;
                continue;
            }
            0x52B580 => {
                esi = self.m.r32(esp.wrapping_add(0x424));
                eax = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x52B58B;
                continue;
            }
            0x52B58B => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B5A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52af70(&mut r) { self.gen_bt.push(0x52B5A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B450, 0x52B5A1);
                eax = self.m.r32(esp.wrapping_add(0x428));
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2B4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52B5C0; continue; }
                pc = 0x52B5B2;
                continue;
            }
            0x52B5B2 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x52B5C0; continue; }
                pc = 0x52B5B6;
                continue;
            }
            0x52B5B6 => {
                self.m.w32(esi.wrapping_add(0x450), (0x960000));
                pc = 0x52B5C0;
                continue;
            }
            0x52B5C0 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52B478; continue; }
                pc = 0x52B5CA;
                continue;
            }
            0x52B5CA => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B5DC => {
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
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x52b5f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52b5f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52B5F0, 0);
        let mut pc = 0x52B5F0u32;
        loop {
            match pc {
            0x52B5F0 => {
                eax = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a != fl_b { pc = 0x52B60B; continue; }
                pc = 0x52B600;
                continue;
            }
            0x52B600 => {
                let addo = 1;
                { let v = (self.m.r32(ecx).wrapping_add(1)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = addo;
                eax = self.m.r32(ecx);
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a == fl_b { pc = 0x52B600; continue; }
                pc = 0x52B60B;
                continue;
            }
            0x52B60B => {
                eax = self.m.r32(ecx);
                self.m.w8(ebp, (0) as u8);
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52B61F; continue; }
                pc = 0x52B618;
                continue;
            }
            0x52B618 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B61F => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a == fl_b { pc = 0x52B643; continue; }
                pc = 0x52B623;
                continue;
            }
            0x52B623 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52B625;
                continue;
            }
            0x52B625 => {
                esi = self.m.r32(ecx);
                ebx = (ebx & !0xFF) | (((self.m.r8(esi.wrapping_add(edx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52B641; continue; }
                pc = 0x52B62E;
                continue;
            }
            0x52B62E => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                self.m.w8(edi.wrapping_add(ebp.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                eax = esi;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                self.m.w32(ecx, (esi));
                if fl_a != fl_b { pc = 0x52B625; continue; }
                pc = 0x52B641;
                continue;
            }
            0x52B641 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x52B643;
                continue;
            }
            0x52B643 => {
                eax = self.m.r32(ecx);
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a != fl_b { pc = 0x52B65B; continue; }
                pc = 0x52B64B;
                continue;
            }
            0x52B64B => {
                pc = 0x52B650;
                continue;
            }
            0x52B650 => {
                let addo = 1;
                { let v = (self.m.r32(ecx).wrapping_add(1)); self.m.w32(ecx, v); }
                fl_a = self.m.r32(ecx); fl_b = addo;
                eax = self.m.r32(ecx);
                fl_a = (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0x20) & 0xFF);
                if fl_a == fl_b { pc = 0x52B650; continue; }
                pc = 0x52B65B;
                continue;
            }
            0x52B65B => {
                self.m.w8(edi.wrapping_add(ebp.wrapping_mul(1)), (0) as u8);
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x52b670 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52b670(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52B670, 0);
        let mut pc = 0x52B670u32;
        loop {
            match pc {
            0x52B670 => {
                edx = self.m.r32(eax.wrapping_add(0x488));
                ecx = self.m.r32(edx.wrapping_add(0x1C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x52B6DD; continue; }
                pc = 0x52B687;
                continue;
            }
            0x52B687 => {
                edx = self.m.r32(edx.wrapping_add(0x24));
                edi = (self.m.r8(edx) as u32);
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52B723; continue; }
                pc = 0x52B695;
                continue;
            }
            0x52B695 => {
                esi = edx.wrapping_add(4);
                pc = 0x52B698;
                continue;
            }
            0x52B698 => {
                edx = esi;
                ecx = ebp;
                pc = 0x52B6A0;
                continue;
            }
            0x52B6A0 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x52B6C0; continue; }
                pc = 0x52B6A6;
                continue;
            }
            0x52B6A6 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52B6BC; continue; }
                pc = 0x52B6AA;
                continue;
            }
            0x52B6AA => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx.wrapping_add(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x52B6C0; continue; }
                pc = 0x52B6B2;
                continue;
            }
            0x52B6B2 => {
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52B6A0; continue; }
                pc = 0x52B6BC;
                continue;
            }
            0x52B6BC => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52B6C5;
                continue;
            }
            0x52B6C0 => {
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let c = (fl_a < fl_b) as u32; let a = ecx; let b = 0xFFFFFFFF; fl_a = a; fl_b = b; fl_c = c; }
                ecx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                pc = 0x52B6C5;
                continue;
            }
            0x52B6C5 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x52B726; continue; }
                pc = 0x52B6C9;
                continue;
            }
            0x52B6C9 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x50;
                esi = esi.wrapping_add(0x50);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52B698; continue; }
                pc = 0x52B6D3;
                continue;
            }
            0x52B6D3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B6DD => {
                edi = self.m.r32(ecx.wrapping_add(8));
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x52B723; continue; }
                pc = 0x52B6E4;
                continue;
            }
            0x52B6E4 => {
                esi = ecx.wrapping_add(0x28);
                pc = 0x52B6E7;
                continue;
            }
            0x52B6E7 => {
                edx = esi;
                ecx = ebp;
                pc = 0x52B6F0;
                continue;
            }
            0x52B6F0 => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x52B710; continue; }
                pc = 0x52B6F6;
                continue;
            }
            0x52B6F6 => {
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x52B70C; continue; }
                pc = 0x52B6FA;
                continue;
            }
            0x52B6FA => {
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(1)) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(edx.wrapping_add(1)) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x52B710; continue; }
                pc = 0x52B702;
                continue;
            }
            0x52B702 => {
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52B6F0; continue; }
                pc = 0x52B70C;
                continue;
            }
            0x52B70C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x52B715;
                continue;
            }
            0x52B710 => {
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let c = (fl_a < fl_b) as u32; let a = ecx; let b = 0xFFFFFFFF; fl_a = a; fl_b = b; fl_c = c; }
                ecx = fl_a.wrapping_sub(fl_b).wrapping_sub(fl_c);
                pc = 0x52B715;
                continue;
            }
            0x52B715 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x52B726; continue; }
                pc = 0x52B719;
                continue;
            }
            0x52B719 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x68;
                esi = esi.wrapping_add(0x68);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52B6E7; continue; }
                pc = 0x52B723;
                continue;
            }
            0x52B723 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x52B726;
                continue;
            }
            0x52B726 => {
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

    /// WA 0x52b730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_52b730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x52B730, 0);
        let mut pc = 0x52B730u32;
        loop {
            match pc {
            0x52B730 => {
                fl_a = esp; fl_b = 0x83C;
                esp = esp.wrapping_sub(0x83C);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = (eax & !0xFF) | (((self.m.r8(edi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                esi = ecx;
                if fl_a == 0 { pc = 0x52BF9C; continue; }
                pc = 0x52B747;
                continue;
            }
            0x52B747 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((0x2F) & 0xFF);
                if fl_a != fl_b { pc = 0x52C0A0; continue; }
                pc = 0x52B74F;
                continue;
            }
            0x52B74F => {
                eax = esp.wrapping_add(0x40);
                ebp = 1;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                edx = edi;
                self.m.w32(esp.wrapping_add(0x10), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B768);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b5f0(&mut r) { self.gen_bt.push(0x52B768); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B768);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BF9C; continue; }
                pc = 0x52B770;
                continue;
            }
            0x52B770 => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x65A068; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B77F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52B77F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B77F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BF64; continue; }
                pc = 0x52B78A;
                continue;
            }
            0x52B78A => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x65A724; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B799);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52B799); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B799);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BF64; continue; }
                pc = 0x52B7A4;
                continue;
            }
            0x52B7A4 => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B7AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_526210(&mut r) { self.gen_bt.push(0x52B7AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B7AE);
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52B89F; continue; }
                pc = 0x52B7B8;
                continue;
            }
            0x52B7B8 => {
                ebp = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ebp.wrapping_add(0x24));
                edx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x350)) & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52B800; continue; }
                pc = 0x52B7D8;
                continue;
            }
            0x52B7D8 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6DB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B7E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52B7E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B7E4);
                ecx = self.m.r32(esi.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B7F2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52B7F2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B7F2);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B800 => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(eax) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x52B837; continue; }
                pc = 0x52B80B;
                continue;
            }
            0x52B80B => {
                ebp = self.m.r32(ebp.wrapping_add(0x18));
                { let v = 0x6D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B819);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x52B819); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B819);
                ecx = self.m.r32(esi.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B829);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52B829); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B829);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B837 => {
                self.m.w32(esp.wrapping_add(0x444), (edx));
                self.m.w32(esp.wrapping_add(0x440), (edx));
                let addo = 0x10;
                ecx = ecx.wrapping_add(0x10);
                fl_a = ecx; fl_b = addo;
                edx = esp.wrapping_add(0x44C);
                self.m.w32(esp.wrapping_add(0x448), (ecx));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x52B858;
                continue;
            }
            0x52B858 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52B858; continue; }
                pc = 0x52B864;
                continue;
            }
            0x52B864 => {
                eax = self.m.r32(esp.wrapping_add(0x84C));
                edx = esp.wrapping_add(0x440);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x128;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B87F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52B87F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B87F);
                esi = self.m.r32(esi.wrapping_add(0x488));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x7E94)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x7E94), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x7E94)); fl_b = addo;
                ebp = 1;
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B89F => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x65A074; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B8AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52B8AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B8AE);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52B910; continue; }
                pc = 0x52B8B5;
                continue;
            }
            0x52B8B5 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = (((self.m.r8(ecx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = ecx.wrapping_add(edi.wrapping_mul(1));
                if fl_a != fl_b { pc = 0x52B8CC; continue; }
                pc = 0x52B8C2;
                continue;
            }
            0x52B8C2 => {
                { let v = 0x6D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52BF7D;
                continue;
            }
            0x52B8CC => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                edx = esp.wrapping_add(0x44C);
                self.m.w32(esp.wrapping_add(0x448), (0xFFFFFFFE));
                self.m.w32(esp.wrapping_add(0x444), (ecx));
                self.m.w32(esp.wrapping_add(0x440), (ecx));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x52B900;
                continue;
            }
            0x52B900 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52B900; continue; }
                pc = 0x52B90B;
                continue;
            }
            0x52B90B => {
                pc = 0x52BCA2;
                continue;
            }
            0x52B910 => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B91F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52B91F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B91F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52B99C; continue; }
                pc = 0x52B926;
                continue;
            }
            0x52B926 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = (((self.m.r8(edx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = edx.wrapping_add(edi.wrapping_mul(1));
                if fl_a == fl_b { pc = 0x52BFFD; continue; }
                pc = 0x52B937;
                continue;
            }
            0x52B937 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x440), (edx));
                edx = esp.wrapping_add(0x44C);
                self.m.w32(esp.wrapping_add(0x448), (ecx));
                self.m.w32(esp.wrapping_add(0x444), (ecx));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x52B968;
                continue;
            }
            0x52B968 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52B968; continue; }
                pc = 0x52B973;
                continue;
            }
            0x52B973 => {
                eax = esp.wrapping_add(0x440);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x850));
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x128;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B98E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52B98E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B98E);
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52B99C => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E84; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B9AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52B9AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B9AB);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BE7B; continue; }
                pc = 0x52B9B6;
                continue;
            }
            0x52B9B6 => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B9C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52B9C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B9C5);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BE7B; continue; }
                pc = 0x52B9D0;
                continue;
            }
            0x52B9D0 => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E9C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B9DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52B9DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B9DF);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD83; continue; }
                pc = 0x52B9EA;
                continue;
            }
            0x52B9EA => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664EA0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52B9F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52B9F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52B9F9);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD83; continue; }
                pc = 0x52BA04;
                continue;
            }
            0x52BA04 => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x65BDE8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BA13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BA13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BA13);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD68; continue; }
                pc = 0x52BA1E;
                continue;
            }
            0x52BA1E => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x65BDE4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BA2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BA2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BA2D);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD68; continue; }
                pc = 0x52BA38;
                continue;
            }
            0x52BA38 => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x65A10C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BA47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BA47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BA47);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BAB9; continue; }
                pc = 0x52BA4E;
                continue;
            }
            0x52BA4E => {
                edx = esp.wrapping_add(0x10);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A348);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BA59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52BA59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BA59);
                eax = (self.m.r16(esp.wrapping_add(0x1C)) as u32);
                ecx = (self.m.r16(esp.wrapping_add(0x1A)) as u32);
                edx = (self.m.r16(esp.wrapping_add(0x18)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (self.m.r16(esp.wrapping_add(0x1A)) as u32);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (self.m.r16(esp.wrapping_add(0x1A)) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (self.m.r16(esp.wrapping_add(0x1C)) as u32);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x38);
                { let v = 0x65A114; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BA8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x52BA8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BA8C);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                { let v = 0x38; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BA96);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x52BA96); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BA96);
                ecx = 5;
                edi = esp.wrapping_add(0x20);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664EA8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BAB1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52BAB1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BAB1);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x52BC04;
                continue;
            }
            0x52BAB9 => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664EB0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BAC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BAC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BAC8);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD09; continue; }
                pc = 0x52BAD3;
                continue;
            }
            0x52BAD3 => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664EB4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BAE2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BAE2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BAE2);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD09; continue; }
                pc = 0x52BAED;
                continue;
            }
            0x52BAED => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664EBC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BAFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BAFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BAFC);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD09; continue; }
                pc = 0x52BB07;
                continue;
            }
            0x52BB07 => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664EC8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BB16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BB16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BB16);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD09; continue; }
                pc = 0x52BB21;
                continue;
            }
            0x52BB21 => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664ED0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BB30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BB30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BB30);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD09; continue; }
                pc = 0x52BB3B;
                continue;
            }
            0x52BB3B => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6620D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BB4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BB4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BB4A);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD09; continue; }
                pc = 0x52BB55;
                continue;
            }
            0x52BB55 => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664F20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BB64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BB64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BB64);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BB80; continue; }
                pc = 0x52BB6B;
                continue;
            }
            0x52BB6B => {
                self.m.w8(0x7A085E, (1) as u8);
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BB80 => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664F28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BB8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BB8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BB8F);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BBA9; continue; }
                pc = 0x52BB96;
                continue;
            }
            0x52BB96 => {
                self.m.w8(0x7A085E, ((eax & 0xFF)) as u8);
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BBA9 => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664F2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BBB8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BBB8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BBB8);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BC22; continue; }
                pc = 0x52BBBF;
                continue;
            }
            0x52BBBF => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x8148)); fl_b = edx;
                ecx = 0x664F34;
                edx = (edx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(eax.wrapping_add(0x8148), (edx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x8148)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52BBEF; continue; }
                pc = 0x52BBEA;
                continue;
            }
            0x52BBEA => {
                ecx = 0x664F38;
                pc = 0x52BBEF;
                continue;
            }
            0x52BBEF => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 5;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664F3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BC01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52BC01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BC01);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x52BC04;
                continue;
            }
            0x52BC04 => {
                ecx = self.m.r32(esi.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BC14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52BC14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BC14);
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BC22 => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664F60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BC31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d2f23(&mut r) { self.gen_bt.push(0x52BC31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BC31);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BCD7; continue; }
                pc = 0x52BC3C;
                continue;
            }
            0x52BC3C => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x814C)); fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x448), (0xFFFFFFFE));
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                self.m.w32(eax.wrapping_add(0x814C), (ecx));
                eax = self.m.r32(esi.wrapping_add(0x488));
                fl_a = self.m.r32(eax.wrapping_add(0x814C)); fl_b = 0;
                edx = self.m.r32(eax.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(esp.wrapping_add(0x444), (ecx));
                self.m.w32(esp.wrapping_add(0x440), (ecx));
                ecx = 0x664F68;
                if fl_a != fl_b { pc = 0x52BC8F; continue; }
                pc = 0x52BC8A;
                continue;
            }
            0x52BC8A => {
                ecx = 0x664FC4;
                pc = 0x52BC8F;
                continue;
            }
            0x52BC8F => {
                edx = esp.wrapping_add(0x44C);
                pc = 0x52BC96;
                continue;
            }
            0x52BC96 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx) as u32)) & 0xFF);
                self.m.w8(edx, ((eax & 0xFF)) as u8);
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                let addo = ebp;
                edx = edx.wrapping_add(ebp);
                fl_a = edx; fl_b = addo;
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52BC96; continue; }
                pc = 0x52BCA2;
                continue;
            }
            0x52BCA2 => {
                eax = esp.wrapping_add(0x440);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x850));
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x128;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BCBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52BCBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BCBD);
                esi = self.m.r32(esi.wrapping_add(0x488));
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x7E8C)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x7E8C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x7E8C)); fl_b = addo;
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BCD7 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(ecx.wrapping_add(0x18));
                { let v = 0x6D2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BCEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x52BCEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BCEB);
                edx = self.m.r32(esi.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BCFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52BCFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BCFB);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BD09 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BD0F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_536810(&mut r) { self.gen_bt.push(0x52BD0F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BD0F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52BD46; continue; }
                pc = 0x52BD13;
                continue;
            }
            0x52BD13 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 5;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664ED8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BD25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52BD25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BD25);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BD38);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52BD38); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BD38);
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BD46 => {
                ecx = self.m.r32(esi.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664EF8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BD5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52BD5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BD5A);
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BD68 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx);
                ecx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ecx, (ebp));
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BD83 => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BD93);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b5f0(&mut r) { self.gen_bt.push(0x52BD93); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BD93);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BDD4; continue; }
                pc = 0x52BD97;
                continue;
            }
            0x52BD97 => {
                ecx = esi.wrapping_add(0x2B4);
                pc = 0x52BDA0;
                continue;
            }
            0x52BDA0 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(edx.wrapping_add(0x24));
                edx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = edx;
                if fl_a == fl_b { pc = 0x52BDB6; continue; }
                pc = 0x52BDB4;
                continue;
            }
            0x52BDB4 => {
                self.m.w32(ecx, (ebp));
                pc = 0x52BDB6;
                continue;
            }
            0x52BDB6 => {
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = 0xD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52BDA0; continue; }
                pc = 0x52BDC0;
                continue;
            }
            0x52BDC0 => {
                self.m.w32(esi.wrapping_add(0x3F0), (ebp));
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BDD4 => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BDE0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b670(&mut r) { self.gen_bt.push(0x52BDE0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BDE0);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52BE2B; continue; }
                pc = 0x52BDE4;
                continue;
            }
            0x52BDE4 => {
                ecx = self.m.r32(esi.wrapping_add(0x488));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = (((self.m.r8(edx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x52BE03; continue; }
                pc = 0x52BDF8;
                continue;
            }
            0x52BDF8 => {
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2B4), (0));
                pc = 0x52BE03;
                continue;
            }
            0x52BE03 => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BE13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b5f0(&mut r) { self.gen_bt.push(0x52BE13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BE13);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BDD4; continue; }
                pc = 0x52BE17;
                continue;
            }
            0x52BE17 => {
                self.m.w32(esi.wrapping_add(0x3F0), (ebp));
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BE2B => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BE3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x52BE3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BE3F);
                ecx = 5;
                edi = esp.wrapping_add(0x40);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BE5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52BE5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BE5A);
                ecx = self.m.r32(esi.wrapping_add(0x298));
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BE6D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52BE6D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BE6D);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BE7B => {
                edx = esp.wrapping_add(0x40);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BE8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b5f0(&mut r) { self.gen_bt.push(0x52BE8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BE8B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BEF1; continue; }
                pc = 0x52BE8F;
                continue;
            }
            0x52BE8F => {
                eax = ebp;
                self.m.w32(esi.wrapping_add(0x2B4), (eax));
                self.m.w32(esi.wrapping_add(0x2B8), (eax));
                self.m.w32(esi.wrapping_add(0x2BC), (eax));
                self.m.w32(esi.wrapping_add(0x2C0), (eax));
                self.m.w32(esi.wrapping_add(0x2C4), (eax));
                self.m.w32(esi.wrapping_add(0x2C8), (eax));
                self.m.w32(esi.wrapping_add(0x2CC), (eax));
                self.m.w32(esi.wrapping_add(0x2D0), (eax));
                self.m.w32(esi.wrapping_add(0x2D4), (eax));
                self.m.w32(esi.wrapping_add(0x2D8), (eax));
                self.m.w32(esi.wrapping_add(0x2DC), (eax));
                self.m.w32(esi.wrapping_add(0x2E0), (eax));
                self.m.w32(esi.wrapping_add(0x2E4), (eax));
                self.m.w32(esi.wrapping_add(0x3F0), (ebp));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BEF1 => {
                eax = esp.wrapping_add(0x40);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BEFD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b670(&mut r) { self.gen_bt.push(0x52BEFD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BEFD);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52BF30; continue; }
                pc = 0x52BF01;
                continue;
            }
            0x52BF01 => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                edx = edi;
                self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2B4), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BF18);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b5f0(&mut r) { self.gen_bt.push(0x52BF18); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BF18);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BEF1; continue; }
                pc = 0x52BF1C;
                continue;
            }
            0x52BF1C => {
                self.m.w32(esi.wrapping_add(0x3F0), (ebp));
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BF30 => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x6D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BF44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x52BF44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BF44);
                ecx = 5;
                edi = esp.wrapping_add(0x40);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BF5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52BF5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BF5F);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x52BF8C;
                continue;
            }
            0x52BF64 => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BF74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b5f0(&mut r) { self.gen_bt.push(0x52BF74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BF74);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52BFAA; continue; }
                pc = 0x52BF78;
                continue;
            }
            0x52BF78 => {
                { let v = 0x6D5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x52BF7D;
                continue;
            }
            0x52BF7D => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BF8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x52BF8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BF8C);
                pc = 0x52BF8C;
                continue;
            }
            0x52BF8C => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x298));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BF9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52BF9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BF9C);
                pc = 0x52BF9C;
                continue;
            }
            0x52BF9C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52BFAA => {
                ecx = esp.wrapping_add(0x40);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BFB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52b670(&mut r) { self.gen_bt.push(0x52BFB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BFB6);
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x52BFF0; continue; }
                pc = 0x52BFBC;
                continue;
            }
            0x52BFBC => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(edx.wrapping_add(0x18));
                { let v = 0x6D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BFD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x52BFD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BFD0);
                ecx = 5;
                edi = esp.wrapping_add(0x40);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664E74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52BFEB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x52BFEB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52BFEB);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x52BF8C;
                continue;
            }
            0x52BFF0 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                fl_a = (((self.m.r8(edx.wrapping_add(edi.wrapping_mul(1))) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                eax = edx.wrapping_add(edi.wrapping_mul(1));
                if fl_a != fl_b { pc = 0x52C02F; continue; }
                pc = 0x52BFFD;
                continue;
            }
            0x52BFFD => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = 0x6D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C011);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x52C011); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52C011);
                ecx = self.m.r32(esi.wrapping_add(0x298));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C021);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_52acb0(&mut r) { self.gen_bt.push(0x52C021); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52C021);
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52C02F => {
                edx = self.m.r32(esi.wrapping_add(0x488));
                self.m.w32(esp.wrapping_add(0x448), (ecx));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                ecx = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                edx = esp.wrapping_add(0x44C);
                self.m.w32(esp.wrapping_add(0x444), (ecx));
                self.m.w32(esp.wrapping_add(0x440), (ecx));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x52C060;
                continue;
            }
            0x52C060 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = ebp;
                eax = eax.wrapping_add(ebp);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52C060; continue; }
                pc = 0x52C06B;
                continue;
            }
            0x52C06B => {
                eax = self.m.r32(esp.wrapping_add(0x84C));
                edx = esp.wrapping_add(0x440);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x128;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C086);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541130(&mut r) { self.gen_bt.push(0x52C086); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52C086);
                esi = self.m.r32(esi.wrapping_add(0x488));
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x7E90)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x7E90), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x7E90)); fl_b = addo;
                eax = ebp;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52C0A0 => {
                eax = self.m.r32(esi.wrapping_add(0x488));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = (((self.m.r8(ecx.wrapping_add(0xD9DC)) as u32) as u8 as i8 as i32) as u32);
                edx = esp.wrapping_add(0x44C);
                self.m.w32(esp.wrapping_add(0x444), (eax));
                self.m.w32(esp.wrapping_add(0x440), (eax));
                self.m.w32(esp.wrapping_add(0x448), (0xFFFFFFFF));
                eax = edi;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                pc = 0x52C0D4;
                continue;
            }
            0x52C0D4 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x52C0D4; continue; }
                pc = 0x52C0E0;
                continue;
            }
            0x52C0E0 => {
                eax = self.m.r32(esp.wrapping_add(0x84C));
                ecx = 0x12C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C0F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9330(&mut r) { self.gen_bt.push(0x52C0F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52C0F1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52C114; continue; }
                pc = 0x52C0F5;
                continue;
            }
            0x52C0F5 => {
                { let v = 0x128; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x444);
                self.m.w32(eax, (0xF));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52C111);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x52C111); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x52B730, 0x52C111);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52C114;
                continue;
            }
            0x52C114 => {
                esi = self.m.r32(esi.wrapping_add(0x488));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x7E8C)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x7E8C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x7E8C)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x83C;
                esp = esp.wrapping_add(0x83C);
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
