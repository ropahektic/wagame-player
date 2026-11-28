//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x1fd91fc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd91fc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD91FC0, 0);
        let mut pc = 0x1FD91FC0u32;
        loop {
            match pc {
            0x1FD91FC0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(8));
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(eax); fl_b = 0x7FFF;
                if fl_a < fl_b { pc = 0x1FD92007; continue; }
                pc = 0x1FD91FD5;
                continue;
            }
            0x1FD91FD5 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(ecx);
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x1FD92002; continue; }
                pc = 0x1FD91FDD;
                continue;
            }
            0x1FD91FDD => {
                esi = eax.wrapping_mul(4);
                pc = 0x1FD91FE4;
                continue;
            }
            0x1FD91FE4 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                self.m.w32(eax.wrapping_add(esi.wrapping_mul(1)), (edx));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(eax);
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                fl_c = (edi >> (1 - 1)) & 1;
                edi = (edi >> (1 & 31));
                fl_a = edi; fl_b = 0;
                self.m.w32(eax, (edi));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                let addo = self.m.r32(eax.wrapping_add(esi.wrapping_mul(1)));
                edx = edx.wrapping_add(self.m.r32(eax.wrapping_add(esi.wrapping_mul(1))));
                fl_a = edx; fl_b = addo;
                fl_a = esi; fl_b = 4;
                esi = esi.wrapping_sub(4);
                if fl_a != fl_b { pc = 0x1FD91FE4; continue; }
                pc = 0x1FD92002;
                continue;
            }
            0x1FD92002 => {
                eax = self.m.r32(ecx.wrapping_add(0x10));
                self.m.w32(eax, (edx));
                pc = 0x1FD92007;
                continue;
            }
            0x1FD92007 => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(ecx.wrapping_add(0xC));
                edx = esi;
                edi = eax.wrapping_add(esi.wrapping_mul(4)).wrapping_sub(4);
                eax = eax.wrapping_add(esi.wrapping_mul(4));
                ebx = self.m.r32(eax);
                fl_a = self.m.r32(edi); fl_b = ebx;
                if fl_a != fl_b { pc = 0x1FD92028; continue; }
                pc = 0x1FD9201C;
                continue;
            }
            0x1FD9201C => {
                eax = self.m.r32(edi.wrapping_sub(4));
                fl_a = edi; fl_b = 4;
                edi = edi.wrapping_sub(4);
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = eax;
                if fl_a == fl_b { pc = 0x1FD9201C; continue; }
                pc = 0x1FD92028;
                continue;
            }
            0x1FD92028 => {
                fl_a = edx; fl_b = esi;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x1FD9204B; continue; }
                pc = 0x1FD9202C;
                continue;
            }
            0x1FD9202C => {
                edi = self.m.r32(ecx.wrapping_add(8));
                ebx = edi.wrapping_add(edx.wrapping_mul(4));
                edi = self.m.r32(edi.wrapping_add(esi.wrapping_mul(4)));
                eax = self.m.r32(ebx);
                self.m.w32(ebx, (edi));
                ebx = self.m.r32(ecx.wrapping_add(8));
                self.m.w32(ebx.wrapping_add(esi.wrapping_mul(4)), (eax));
                ebx = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(eax.wrapping_mul(4)), (esi));
                ebx = self.m.r32(ecx.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(edi.wrapping_mul(4)), (edx));
                pc = 0x1FD9204B;
                continue;
            }
            0x1FD9204B => {
                eax = self.m.r32(ecx.wrapping_add(0xC));
                { let v = (self.m.r32(eax.wrapping_add(edx.wrapping_mul(4))).wrapping_add(1)); self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)), v); }
                fl_a = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4))); fl_b = 0;
                edx = edx.wrapping_sub(1);
                fl_a = edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x1FD92066; continue; }
                pc = 0x1FD92054;
                continue;
            }
            0x1FD92054 => {
                eax = edx.wrapping_mul(4);
                pc = 0x1FD9205B;
                continue;
            }
            0x1FD9205B => {
                edx = self.m.r32(ecx.wrapping_add(0x10));
                { let v = (self.m.r32(edx.wrapping_add(eax.wrapping_mul(1))).wrapping_add(1)); self.m.w32(edx.wrapping_add(eax.wrapping_mul(1)), v); }
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1))); fl_b = 0;
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x1FD9205B; continue; }
                pc = 0x1FD92066;
                continue;
            }
            0x1FD92066 => {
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

    /// WA 0x1fd92070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd92070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD92070, 0);
        let mut pc = 0x1FD92070u32;
        loop {
            match pc {
            0x1FD92070 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                ebp = esp;
                fl_a = esp; fl_b = 4;
                esp = esp.wrapping_sub(4);
                self.m.w32(eax, (0));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6C4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9208D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD9208D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD9208D);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x1FD9209F; continue; }
                pc = 0x1FD92093;
                continue;
            }
            0x1FD92093 => {
                eax = 0xFFFFFFFF;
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
            0x1FD9209F => {
                edi = esi;
                eax = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0x1B1;
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                eax = self.m.r32(ebp.wrapping_add(0xC));
                self.m.w32(esi, (eax));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x24), (eax));
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                self.m.w32(ebp.wrapping_sub(4), (0xFFFFFFFF));
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x28), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(4), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD920D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD920D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD920D7);
                self.m.w32(esi.wrapping_add(0x18), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD9215D; continue; }
                pc = 0x1FD920DE;
                continue;
            }
            0x1FD920DE => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                ebx = esi.wrapping_add(0x2C);
                pc = 0x1FD920E3;
                continue;
            }
            0x1FD920E3 => {
                { let v = 9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD920EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92230(&mut r) { self.gen_bt.push(0x1FD920EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD920EB);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD9215D; continue; }
                pc = 0x1FD920F6;
                continue;
            }
            0x1FD920F6 => {
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = 0x51;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD920E3; continue; }
                pc = 0x1FD920FF;
                continue;
            }
            0x1FD920FF => {
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x694);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9210D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92230(&mut r) { self.gen_bt.push(0x1FD9210D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD9210D);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD9215D; continue; }
                pc = 0x1FD92118;
                continue;
            }
            0x1FD92118 => {
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(0x680);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92126);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92230(&mut r) { self.gen_bt.push(0x1FD92126); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD92126);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD9215D; continue; }
                pc = 0x1FD92131;
                continue;
            }
            0x1FD92131 => {
                eax = 4;
                ecx = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x6B4), (0x20000));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x6A8), (eax));
                self.m.w32(esi.wrapping_add(0x6AC), (eax));
                eax = 1;
                self.m.w32(ecx, (esi));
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
            0x1FD9215D => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD9216A; continue; }
                pc = 0x1FD92164;
                continue;
            }
            0x1FD92164 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9216A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9216A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD9216A);
                pc = 0x1FD9216A;
                continue;
            }
            0x1FD9216A => {
                ebx = esi.wrapping_add(0x2C);
                edi = 0x51;
                pc = 0x1FD92172;
                continue;
            }
            0x1FD92172 => {
                fl_a = self.m.r32(ebx); fl_b = 0;
                if fl_a == fl_b { pc = 0x1FD9219B; continue; }
                pc = 0x1FD92177;
                continue;
            }
            0x1FD92177 => {
                eax = self.m.r32(ebx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92180);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92180); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD92180);
                eax = self.m.r32(ebx.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92189);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92189); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD92189);
                eax = self.m.r32(ebx.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92192);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92192); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD92192);
                eax = self.m.r32(ebx.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9219B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9219B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD9219B);
                pc = 0x1FD9219B;
                continue;
            }
            0x1FD9219B => {
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                if fl_a != 0 { pc = 0x1FD92172; continue; }
                pc = 0x1FD921A1;
                continue;
            }
            0x1FD921A1 => {
                fl_a = self.m.r32(esi.wrapping_add(0x680)); fl_b = 0;
                if fl_a == fl_b { pc = 0x1FD921DA; continue; }
                pc = 0x1FD921AA;
                continue;
            }
            0x1FD921AA => {
                eax = self.m.r32(esi.wrapping_add(0x68C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD921B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD921B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD921B6);
                eax = self.m.r32(esi.wrapping_add(0x688));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD921C2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD921C2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD921C2);
                eax = self.m.r32(esi.wrapping_add(0x684));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD921CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD921CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD921CE);
                eax = self.m.r32(esi.wrapping_add(0x690));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD921DA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD921DA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD921DA);
                pc = 0x1FD921DA;
                continue;
            }
            0x1FD921DA => {
                fl_a = self.m.r32(esi.wrapping_add(0x694)); fl_b = 0;
                if fl_a == fl_b { pc = 0x1FD92213; continue; }
                pc = 0x1FD921E3;
                continue;
            }
            0x1FD921E3 => {
                eax = self.m.r32(esi.wrapping_add(0x6A0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD921EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD921EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD921EF);
                eax = self.m.r32(esi.wrapping_add(0x69C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD921FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD921FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD921FB);
                eax = self.m.r32(esi.wrapping_add(0x698));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92207);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92207); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD92207);
                eax = self.m.r32(esi.wrapping_add(0x6A4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92213);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92213); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD92213);
                pc = 0x1FD92213;
                continue;
            }
            0x1FD92213 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92219);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92219); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92070, 0x1FD92219);
                eax = self.m.r32(ebp.wrapping_sub(4));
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

    /// WA 0x1fd92230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd92230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD92230, 0);
        let mut pc = 0x1FD92230u32;
        loop {
            match pc {
            0x1FD92230 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                esi = self.m.r32(ebp.wrapping_add(8));
                eax = edi.wrapping_mul(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9224A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD9224A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92230, 0x1FD9224A);
                self.m.w32(esi.wrapping_add(4), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD9229A; continue; }
                pc = 0x1FD92251;
                continue;
            }
            0x1FD92251 => {
                edi = edi.wrapping_mul(4).wrapping_add(4);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9225E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD9225E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92230, 0x1FD9225E);
                self.m.w32(esi.wrapping_add(8), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD92291; continue; }
                pc = 0x1FD92265;
                continue;
            }
            0x1FD92265 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9226B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD9226B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92230, 0x1FD9226B);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD92288; continue; }
                pc = 0x1FD92272;
                continue;
            }
            0x1FD92272 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92278);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD92278); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92230, 0x1FD92278);
                self.m.w32(esi.wrapping_add(0x10), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x1FD922A9; continue; }
                pc = 0x1FD9227F;
                continue;
            }
            0x1FD9227F => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92288);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92288); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92230, 0x1FD92288);
                pc = 0x1FD92288;
                continue;
            }
            0x1FD92288 => {
                eax = self.m.r32(esi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92291);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92291); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92230, 0x1FD92291);
                pc = 0x1FD92291;
                continue;
            }
            0x1FD92291 => {
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9229A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9229A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92230, 0x1FD9229A);
                pc = 0x1FD9229A;
                continue;
            }
            0x1FD9229A => {
                eax = 0xFFFFFFFF;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi, (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x1FD922A9 => {
                ecx = self.m.r32(esi);
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)), (0));
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD922F3; continue; }
                pc = 0x1FD922B9;
                continue;
            }
            0x1FD922B9 => {
                edx = eax.wrapping_mul(4);
                pc = 0x1FD922C0;
                continue;
            }
            0x1FD922C0 => {
                ecx = eax.wrapping_sub(1);
                edi = self.m.r32(esi.wrapping_add(4));
                self.m.w32(edi.wrapping_add(ecx.wrapping_mul(4)), (eax));
                eax = self.m.r32(esi.wrapping_add(8));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)), (ecx));
                edi = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(edi.wrapping_add(edx.wrapping_mul(1)), (1));
                edi = self.m.r32(esi.wrapping_add(0x10));
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)));
                fl_a = edx; fl_b = 4;
                edx = edx.wrapping_sub(4);
                let addo = self.m.r32(edi);
                eax = eax.wrapping_add(self.m.r32(edi));
                fl_a = eax; fl_b = addo;
                self.m.w32(edi.wrapping_sub(4), (eax));
                fl_a = edx; fl_b = 4;
                eax = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x1FD922C0; continue; }
                pc = 0x1FD922F3;
                continue;
            }
            0x1FD922F3 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(eax, (0));
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// lflmb10N.dll fltLoad (stdcall request): the LTRI decoder
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd924c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD924C0, 0);
        let mut pc = 0x1FD924C0u32;
        loop {
            match pc {
            0x1FD924C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebp = esp;
                fl_a = esp; fl_b = 0x68;
                esp = esp.wrapping_sub(0x68);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x1C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (ecx));
                self.m.w32(ebp.wrapping_sub(0x14), (ecx));
                self.m.w32(eax, (ecx));
                self.m.w32(eax.wrapping_add(4), (ecx));
                eax = self.m.r32(ebx);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x1FD924F0; continue; }
                pc = 0x1FD924E2;
                continue;
            }
            0x1FD924E2 => {
                eax = 0xFFFFFFF8;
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
            0x1FD924F0 => {
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92500);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd93050(&mut r) { self.gen_bt.push(0x1FD92500); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92500);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x1FD92518; continue; }
                pc = 0x1FD9250A;
                continue;
            }
            0x1FD9250A => {
                eax = 0xFFFFFFF6;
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
            0x1FD92518 => {
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x3C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92527);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd93056(&mut r) { self.gen_bt.push(0x1FD92527); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92527);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0x1C;
                if fl_a == fl_b { pc = 0x1FD92539; continue; }
                pc = 0x1FD9252F;
                continue;
            }
            0x1FD9252F => {
                esi = 0xFFFFFFF9;
                pc = 0x1FD928AD;
                continue;
            }
            0x1FD92539 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x3C)); fl_b = 0x6952544C;
                if fl_a != fl_b { pc = 0x1FD9258B; continue; }
                pc = 0x1FD92542;
                continue;
            }
            0x1FD92542 => {
                esi = ebp.wrapping_sub(0x3C);
                edi = ebp.wrapping_sub(0x68);
                ecx = 7;
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                eax = ebp.wrapping_sub(0x4C);
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9255E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd93056(&mut r) { self.gen_bt.push(0x1FD9255E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9255E);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0x10;
                if fl_a == fl_b { pc = 0x1FD92570; continue; }
                pc = 0x1FD92566;
                continue;
            }
            0x1FD92566 => {
                esi = 0xFFFFFFF9;
                pc = 0x1FD928AD;
                continue;
            }
            0x1FD92570 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x64)); fl_b = 0x28;
                if fl_a <= fl_b { pc = 0x1FD9258B; continue; }
                pc = 0x1FD92576;
                continue;
            }
            0x1FD92576 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(0x64));
                fl_a = eax; fl_b = 0x30;
                eax = eax.wrapping_sub(0x30);
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92588);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9305c(&mut r) { self.gen_bt.push(0x1FD92588); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92588);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x1FD9258B;
                continue;
            }
            0x1FD9258B => {
                eax = self.m.r32(ebx.wrapping_add(4));
                ecx = self.m.r32(ebx.wrapping_add(0x448));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD925A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92070(&mut r) { self.gen_bt.push(0x1FD925A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD925A6);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x1FD925B5; continue; }
                pc = 0x1FD925AE;
                continue;
            }
            0x1FD925AE => {
                esi = eax;
                pc = 0x1FD92788;
                continue;
            }
            0x1FD925B5 => {
                esi = 0xFFFFFFFF;
                { let v = 0x20000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD925C4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD925C4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD925C4);
                ecx = self.m.r32(ebp.wrapping_sub(8));
                self.m.w32(ecx.wrapping_add(0x10), (eax));
                ecx = self.m.r32(ebp.wrapping_sub(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x1FD926CB; continue; }
                pc = 0x1FD925D7;
                continue;
            }
            0x1FD925D7 => {
                { let v = 0x20000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD925E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD925E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD925E1);
                ecx = self.m.r32(ebp.wrapping_sub(8));
                self.m.w32(ecx.wrapping_add(0x14), (eax));
                ecx = self.m.r32(ebp.wrapping_sub(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x1FD926CB; continue; }
                pc = 0x1FD925F4;
                continue;
            }
            0x1FD925F4 => {
                ecx = self.m.r32(ecx.wrapping_add(0x10));
                self.m.w32(ecx, (0xFFFF8AD0));
                ecx = 0x7530;
                eax = self.m.r32(ebp.wrapping_sub(8));
                edx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edx.wrapping_add(4), (ecx));
                eax = self.m.r32(ebp.wrapping_sub(8));
                self.m.w32(ebp.wrapping_sub(0xC), (0));
                edx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edx.wrapping_add(8), (ecx));
                eax = self.m.r32(ebp.wrapping_sub(8));
                edx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(edx.wrapping_add(0xC), (ecx));
                pc = 0x1FD92624;
                continue;
            }
            0x1FD92624 => {
                edi = self.m.r32(ebp.wrapping_sub(8));
                esi = edi.wrapping_add(0x6C1);
                eax = (eax & !0xFF) | (((self.m.r8(esi) as u32)) & 0xFF);
                fl_c = ((((eax & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                eax = (eax & !0xFF) | ((((((eax & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi, ((eax & 0xFF)) as u8);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x1FD9267B; continue; }
                pc = 0x1FD92638;
                continue;
            }
            0x1FD92638 => {
                eax = self.m.r32(edi.wrapping_add(0x20));
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = eax;
                if fl_a < fl_b { pc = 0x1FD92666; continue; }
                pc = 0x1FD92640;
                continue;
            }
            0x1FD92640 => {
                eax = self.m.r32(edi.wrapping_add(4));
                ecx = self.m.r32(edi.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92650);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd93056(&mut r) { self.gen_bt.push(0x1FD92650); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92650);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x20), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD926C4; continue; }
                pc = 0x1FD9265A;
                continue;
            }
            0x1FD9265A => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x1FD926C4; continue; }
                pc = 0x1FD9265F;
                continue;
            }
            0x1FD9265F => {
                self.m.w32(edi.wrapping_add(0x1C), (0));
                pc = 0x1FD92666;
                continue;
            }
            0x1FD92666 => {
                eax = self.m.r32(edi.wrapping_add(0x18));
                ecx = self.m.r32(edi.wrapping_add(0x1C));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(ecx.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edi.wrapping_add(0x6C0), ((eax & 0xFF)) as u8);
                { let v = (self.m.r32(edi.wrapping_add(0x1C)).wrapping_add(1)); self.m.w32(edi.wrapping_add(0x1C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x1C)); fl_b = 0;
                self.m.w8(esi, (0x80) as u8);
                pc = 0x1FD9267B;
                continue;
            }
            0x1FD9267B => {
                eax = (eax & !0xFF) | (((self.m.r8(edi.wrapping_add(0x6C0)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(esi) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                esi = 1;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x20), (edx));
                pc = 0x1FD92690;
                continue;
            }
            0x1FD92690 => {
                fl_a = esi; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD926CB; continue; }
                pc = 0x1FD92695;
                continue;
            }
            0x1FD92695 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                ecx = self.m.r32(ebp.wrapping_sub(0x20));
                let addo = 0x6B8;
                eax = eax.wrapping_add(0x6B8);
                fl_a = eax; fl_b = addo;
                { let v = (self.m.r32(ebp.wrapping_sub(0xC)).wrapping_add(1)); self.m.w32(ebp.wrapping_sub(0xC), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0;
                edx = self.m.r32(eax);
                fl_a = self.m.r32(ebp.wrapping_sub(0xC)); fl_b = 0x11;
                esi = ecx.wrapping_add(edx.wrapping_mul(2));
                self.m.w32(eax, (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92624; continue; }
                pc = 0x1FD926B4;
                continue;
            }
            0x1FD926B4 => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                esi = 1;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                pc = 0x1FD92788;
                continue;
            }
            0x1FD926C4 => {
                esi = 0xFFFFFFF9;
                pc = 0x1FD92690;
                continue;
            }
            0x1FD926CB => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(eax.wrapping_add(0x10));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD926DB; continue; }
                pc = 0x1FD926D5;
                continue;
            }
            0x1FD926D5 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD926DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD926DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD926DB);
                pc = 0x1FD926DB;
                continue;
            }
            0x1FD926DB => {
                eax = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(eax.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD926EB; continue; }
                pc = 0x1FD926E5;
                continue;
            }
            0x1FD926E5 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD926EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD926EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD926EB);
                pc = 0x1FD926EB;
                continue;
            }
            0x1FD926EB => {
                self.m.w32(ebp.wrapping_sub(0x20), (0x51));
                eax = self.m.r32(ebp.wrapping_sub(8));
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                edi = eax.wrapping_add(0x38);
                pc = 0x1FD926FB;
                continue;
            }
            0x1FD926FB => {
                eax = self.m.r32(edi);
                let addo = 0x14;
                edi = edi.wrapping_add(0x14);
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92706);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92706); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92706);
                eax = self.m.r32(edi.wrapping_sub(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9270F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9270F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9270F);
                eax = self.m.r32(edi.wrapping_sub(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92718);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92718); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92718);
                eax = self.m.r32(edi.wrapping_sub(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92721);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92721); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92721);
                { let v = (self.m.r32(ebp.wrapping_sub(0x20)).wrapping_sub(1)); self.m.w32(ebp.wrapping_sub(0x20), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0;
                if fl_a != 0 { pc = 0x1FD926FB; continue; }
                pc = 0x1FD92726;
                continue;
            }
            0x1FD92726 => {
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                ecx = self.m.r32(eax.wrapping_add(0x68C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92735);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92735); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92735);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                edx = self.m.r32(ecx.wrapping_add(0x688));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92744);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92744); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92744);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                edx = self.m.r32(ecx.wrapping_add(0x684));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92753);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92753); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92753);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                edx = self.m.r32(ecx.wrapping_add(0x690));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92762);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92762); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92762);
                eax = self.m.r32(ebp.wrapping_sub(0xC));
                let addo = 0x694;
                eax = eax.wrapping_add(0x694);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92770);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd929c0(&mut r) { self.gen_bt.push(0x1FD92770); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92770);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                edx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9277F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9277F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9277F);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92788);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92788); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92788);
                pc = 0x1FD92788;
                continue;
            }
            0x1FD92788 => {
                fl_a = esi; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD928AD; continue; }
                pc = 0x1FD92791;
                continue;
            }
            0x1FD92791 => {
                eax = self.m.r32(ebx.wrapping_add(4));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = ecx.wrapping_mul(2).wrapping_add(8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD927A4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9304a(&mut r) { self.gen_bt.push(0x1FD927A4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD927A4);
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x1FD927B5; continue; }
                pc = 0x1FD927AB;
                continue;
            }
            0x1FD927AB => {
                esi = 0xFFFFFFFF;
                pc = 0x1FD928AD;
                continue;
            }
            0x1FD927B5 => {
                eax = self.m.r32(ebx.wrapping_add(0x46C));
                ecx = self.m.r32(ebx.wrapping_add(4));
                edx = self.m.r32(eax.wrapping_add(0x4C));
                self.m.w32(ecx.wrapping_add(0x44), (edx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ebx.wrapping_add(0x46C));
                edx = self.m.r32(eax.wrapping_add(0x4C));
                self.m.w32(ecx.wrapping_add(0x48), (edx));
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ebx.wrapping_add(0x46C));
                edx = self.m.r32(eax.wrapping_add(0x3C));
                self.m.w32(ecx.wrapping_add(0x2C), (edx));
                fl_a = self.m.r32(ebp.wrapping_sub(0x3C)); fl_b = 0x4952544C;
                if fl_a != fl_b { pc = 0x1FD9280F; continue; }
                pc = 0x1FD927EB;
                continue;
            }
            0x1FD927EB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x1FD927ED;
                continue;
            }
            0x1FD927ED => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x26)) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x27)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1A), ((ecx & 0xFF)) as u8);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 8;
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x2C)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1F), ((edx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x20), ((ecx & 0xFF)) as u8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD927ED; continue; }
                pc = 0x1FD9280D;
                continue;
            }
            0x1FD9280D => {
                pc = 0x1FD92831;
                continue;
            }
            0x1FD9280F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x1FD92811;
                continue;
            }
            0x1FD92811 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x42)) as u32)) & 0xFF);
                edx = (edx & !0xFF) | (((self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x43)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1A), ((ecx & 0xFF)) as u8);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 8;
                ecx = (ecx & !0xFF) | (((self.m.r8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x48)) as u32)) & 0xFF);
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x1F), ((edx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x20), ((ecx & 0xFF)) as u8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92811; continue; }
                pc = 0x1FD92831;
                continue;
            }
            0x1FD92831 => {
                edi = self.m.r32(ebx.wrapping_add(4));
                ecx = ebp.wrapping_sub(0x1C);
                eax = self.m.r32(edi.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92841);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd93062(&mut r) { self.gen_bt.push(0x1FD92841); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92841);
                self.m.w32(edi.wrapping_add(0x28), (eax));
                edi = 0;
                fl_a = 0; fl_b = 0;
                ecx = self.m.r32(ebx.wrapping_add(4));
                fl_a = self.m.r32(ecx.wrapping_add(0xC)); fl_b = edi;
                if fl_a <= fl_b { pc = 0x1FD928AD; continue; }
                pc = 0x1FD9284E;
                continue;
            }
            0x1FD9284E => {
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                ecx = self.m.r32(ebp.wrapping_sub(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9285B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92a00(&mut r) { self.gen_bt.push(0x1FD9285B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9285B);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esi = eax;
                fl_a = esi; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD928AD; continue; }
                pc = 0x1FD92865;
                continue;
            }
            0x1FD92865 => {
                ecx = self.m.r32(ebx.wrapping_add(4));
                eax = self.m.r32(ebx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 8;
                fl_a = eax; fl_b = 0;
                fl_a = edi; fl_b = 1;
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                edx = edx & 4;
                fl_a = edx; fl_b = 0;
                eax = eax | edx;
                fl_a = eax; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_sub(0x14));
                eax = eax | 0x13;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x46C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(ebx.wrapping_add(8));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9289A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x1FD9289A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9289A);
                let addo = 0x1C;
                esp = esp.wrapping_add(0x1C);
                fl_a = esp; fl_b = addo;
                esi = eax;
                fl_a = esi; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD928AD; continue; }
                pc = 0x1FD928A4;
                continue;
            }
            0x1FD928A4 => {
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = 0;
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = self.m.r32(eax.wrapping_add(0xC)); fl_b = edi;
                if fl_a > fl_b { pc = 0x1FD9284E; continue; }
                pc = 0x1FD928AD;
                continue;
            }
            0x1FD928AD => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x1FD928BC; continue; }
                pc = 0x1FD928B3;
                continue;
            }
            0x1FD928B3 => {
                eax = self.m.r32(ebp.wrapping_sub(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD928BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD928BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD928BC);
                pc = 0x1FD928BC;
                continue;
            }
            0x1FD928BC => {
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x1FD9299F; continue; }
                pc = 0x1FD928C6;
                continue;
            }
            0x1FD928C6 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD928D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD928D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD928D2);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edi = 0x51;
                edx = self.m.r32(ecx.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD928E3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD928E3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD928E3);
                ebx = self.m.r32(ebp.wrapping_sub(4));
                let addo = 0x38;
                ebx = ebx.wrapping_add(0x38);
                fl_a = ebx; fl_b = addo;
                pc = 0x1FD928E9;
                continue;
            }
            0x1FD928E9 => {
                eax = self.m.r32(ebx);
                let addo = 0x14;
                ebx = ebx.wrapping_add(0x14);
                fl_a = ebx; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD928F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD928F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD928F4);
                eax = self.m.r32(ebx.wrapping_sub(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD928FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD928FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD928FD);
                eax = self.m.r32(ebx.wrapping_sub(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92906);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92906); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92906);
                eax = self.m.r32(ebx.wrapping_sub(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9290F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9290F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9290F);
                edi = edi.wrapping_sub(1);
                fl_a = edi; fl_b = 0;
                if fl_a != 0 { pc = 0x1FD928E9; continue; }
                pc = 0x1FD92912;
                continue;
            }
            0x1FD92912 => {
                eax = self.m.r32(ebp.wrapping_sub(4));
                ecx = self.m.r32(eax.wrapping_add(0x68C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92921);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92921); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92921);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ecx.wrapping_add(0x688));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92930);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92930); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92930);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ecx.wrapping_add(0x684));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9293F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9293F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9293F);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ecx.wrapping_add(0x690));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9294E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9294E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9294E);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ecx.wrapping_add(0x6A0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9295D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9295D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9295D);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ecx.wrapping_add(0x69C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9296C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9296C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9296C);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ecx.wrapping_add(0x698));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9297B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9297B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9297B);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ecx.wrapping_add(0x6A4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9298A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9298A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9298A);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                edx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92996);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD92996); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD92996);
                ecx = self.m.r32(ebp.wrapping_sub(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD9299F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD9299F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD9299F);
                pc = 0x1FD9299F;
                continue;
            }
            0x1FD9299F => {
                eax = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD929A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd93038(&mut r) { self.gen_bt.push(0x1FD929A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD924C0, 0x1FD929A8);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = esi;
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x1fd929c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd929c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD929C0, 0);
        let mut pc = 0x1FD929C0u32;
        loop {
            match pc {
            0x1FD929C0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                eax = self.m.r32(esi.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD929D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD929D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD929C0, 0x1FD929D0);
                eax = self.m.r32(esi.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD929D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD929D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD929C0, 0x1FD929D9);
                eax = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD929E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD929E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD929C0, 0x1FD929E2);
                eax = self.m.r32(esi.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD929EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd9303e(&mut r) { self.gen_bt.push(0x1FD929EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD929C0, 0x1FD929EB);
                eax = 1;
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

    /// WA 0x1fd92a00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd92a00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD92A00, 0);
        let mut pc = 0x1FD92A00u32;
        loop {
            match pc {
            0x1FD92A00 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(8));
                ebp = esp;
                fl_a = esp; fl_b = 0x28;
                esp = esp.wrapping_sub(0x28);
                ecx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0xFFFFFFFF;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(8), (ecx));
                self.m.w8(ebp.wrapping_sub(1), (0) as u8);
                let addo = 4;
                { let v = (self.m.r32(ebp.wrapping_sub(8)).wrapping_add(4)); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = addo;
                edi = self.m.r32(eax.wrapping_add(0x10));
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                self.m.w32(ecx, (0xFFFF8AD0));
                pc = 0x1FD92A2C;
                continue;
            }
            0x1FD92A2C => {
                eax = ebp.wrapping_sub(0x28);
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edx.wrapping_add(0x6AC));
                ecx = ecx.wrapping_add(ecx.wrapping_mul(8));
                let addo = self.m.r32(edx.wrapping_add(0x6A8));
                ecx = ecx.wrapping_add(self.m.r32(edx.wrapping_add(0x6A8)));
                fl_a = ecx; fl_b = addo;
                fl_c = ((ecx as u64) >> (32 - 2)) as u32 & 1;
                ecx = ecx.wrapping_shl(2 & 31);
                fl_a = ecx; fl_b = 0;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(4));
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = 0x2C;
                ecx = ecx.wrapping_add(0x2C);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92A54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92e50(&mut r) { self.gen_bt.push(0x1FD92A54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92A00, 0x1FD92A54);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92E2A; continue; }
                pc = 0x1FD92A60;
                continue;
            }
            0x1FD92A60 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                edx = self.m.r32(ebp.wrapping_sub(0x28));
                ecx = self.m.r32(eax.wrapping_add(0x6A8));
                self.m.w32(eax.wrapping_add(0x6AC), (ecx));
                self.m.w32(eax.wrapping_add(0x6A8), (edx));
                eax = 1;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92E2A; continue; }
                pc = 0x1FD92A86;
                continue;
            }
            0x1FD92A86 => {
                eax = self.m.r32(ebp.wrapping_sub(0x28));
                fl_a = eax; fl_b = 8;
                if fl_a > fl_b { pc = 0x1FD92D9C; continue; }
                pc = 0x1FD92A92;
                continue;
            }
            0x1FD92A92 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ecx = (ecx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x1FD92E44)) as u32)) & 0xFF);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x1FD92E34));
                continue;
            }
            0x1FD92AA1 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x1FD92B5C; continue; }
                pc = 0x1FD92AAB;
                continue;
            }
            0x1FD92AAB => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x680;
                eax = eax.wrapping_add(0x680);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                pc = 0x1FD92AB8;
                continue;
            }
            0x1FD92AB8 => {
                eax = ebp.wrapping_sub(0x24);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92AC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92e50(&mut r) { self.gen_bt.push(0x1FD92AC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92A00, 0x1FD92AC9);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92E2A; continue; }
                pc = 0x1FD92AD5;
                continue;
            }
            0x1FD92AD5 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92AE8; continue; }
                pc = 0x1FD92ADB;
                continue;
            }
            0x1FD92ADB => {
                eax = self.m.r32(ebp.wrapping_sub(0x24));
                fl_a = eax; fl_b = 0x3F;
                eax = eax.wrapping_sub(0x3F);
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                pc = 0x1FD92AEB;
                continue;
            }
            0x1FD92AE8 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x24));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(0x24)));
                fl_a = esi; fl_b = addo;
                pc = 0x1FD92AEB;
                continue;
            }
            0x1FD92AEB => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x24)); fl_b = 0x40;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x1FD92AB8; continue; }
                pc = 0x1FD92AF1;
                continue;
            }
            0x1FD92AF1 => {
                eax = 1;
                self.m.w32(ebp.wrapping_sub(0x14), (esi));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92E2A; continue; }
                pc = 0x1FD92B02;
                continue;
            }
            0x1FD92B02 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x694;
                eax = eax.wrapping_add(0x694);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                pc = 0x1FD92B0F;
                continue;
            }
            0x1FD92B0F => {
                eax = ebp.wrapping_sub(0x20);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92B20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92e50(&mut r) { self.gen_bt.push(0x1FD92B20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92A00, 0x1FD92B20);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92B55; continue; }
                pc = 0x1FD92B28;
                continue;
            }
            0x1FD92B28 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92B3B; continue; }
                pc = 0x1FD92B2E;
                continue;
            }
            0x1FD92B2E => {
                eax = self.m.r32(ebp.wrapping_sub(0x20));
                fl_a = eax; fl_b = 0x3F;
                eax = eax.wrapping_sub(0x3F);
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                pc = 0x1FD92B3E;
                continue;
            }
            0x1FD92B3B => {
                let addo = self.m.r32(ebp.wrapping_sub(0x20));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(0x20)));
                fl_a = esi; fl_b = addo;
                pc = 0x1FD92B3E;
                continue;
            }
            0x1FD92B3E => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x20)); fl_b = 0x40;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x1FD92B0F; continue; }
                pc = 0x1FD92B44;
                continue;
            }
            0x1FD92B44 => {
                eax = 1;
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x1FD92C0A; continue; }
                pc = 0x1FD92B55;
                continue;
            }
            0x1FD92B55 => {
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
            0x1FD92B5C => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x694;
                eax = eax.wrapping_add(0x694);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                pc = 0x1FD92B69;
                continue;
            }
            0x1FD92B69 => {
                eax = ebp.wrapping_sub(0x1C);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92B7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92e50(&mut r) { self.gen_bt.push(0x1FD92B7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92A00, 0x1FD92B7A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92E2A; continue; }
                pc = 0x1FD92B86;
                continue;
            }
            0x1FD92B86 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92B99; continue; }
                pc = 0x1FD92B8C;
                continue;
            }
            0x1FD92B8C => {
                eax = self.m.r32(ebp.wrapping_sub(0x1C));
                fl_a = eax; fl_b = 0x3F;
                eax = eax.wrapping_sub(0x3F);
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                pc = 0x1FD92B9C;
                continue;
            }
            0x1FD92B99 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x1C));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(0x1C)));
                fl_a = esi; fl_b = addo;
                pc = 0x1FD92B9C;
                continue;
            }
            0x1FD92B9C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = 0x40;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x1FD92B69; continue; }
                pc = 0x1FD92BA2;
                continue;
            }
            0x1FD92BA2 => {
                eax = 1;
                self.m.w32(ebp.wrapping_sub(0x14), (esi));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92E2A; continue; }
                pc = 0x1FD92BB3;
                continue;
            }
            0x1FD92BB3 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 0x680;
                eax = eax.wrapping_add(0x680);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(0xC), (eax));
                pc = 0x1FD92BC0;
                continue;
            }
            0x1FD92BC0 => {
                eax = ebp.wrapping_sub(0x18);
                ecx = self.m.r32(ebp.wrapping_sub(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92BD1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd92e50(&mut r) { self.gen_bt.push(0x1FD92BD1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92A00, 0x1FD92BD1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92E2A; continue; }
                pc = 0x1FD92BDD;
                continue;
            }
            0x1FD92BDD => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92BF0; continue; }
                pc = 0x1FD92BE3;
                continue;
            }
            0x1FD92BE3 => {
                eax = self.m.r32(ebp.wrapping_sub(0x18));
                fl_a = eax; fl_b = 0x3F;
                eax = eax.wrapping_sub(0x3F);
                fl_c = ((eax as u64) >> (32 - 6)) as u32 & 1;
                eax = eax.wrapping_shl(6 & 31);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                pc = 0x1FD92BF3;
                continue;
            }
            0x1FD92BF0 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x18));
                esi = esi.wrapping_add(self.m.r32(ebp.wrapping_sub(0x18)));
                fl_a = esi; fl_b = addo;
                pc = 0x1FD92BF3;
                continue;
            }
            0x1FD92BF3 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = 0x40;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x1FD92BC0; continue; }
                pc = 0x1FD92BF9;
                continue;
            }
            0x1FD92BF9 => {
                eax = 1;
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD92E2A; continue; }
                pc = 0x1FD92C0A;
                continue;
            }
            0x1FD92C0A => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x1FD92C10; continue; }
                pc = 0x1FD92C0E;
                continue;
            }
            0x1FD92C0E => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x1FD92C10;
                continue;
            }
            0x1FD92C10 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x1FD92C24; continue; }
                pc = 0x1FD92C1F;
                continue;
            }
            0x1FD92C1F => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                pc = 0x1FD92C24;
                continue;
            }
            0x1FD92C24 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x1FD92C52; continue; }
                pc = 0x1FD92C2A;
                continue;
            }
            0x1FD92C2A => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(ecx.wrapping_sub(4));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x1FD92C3C; continue; }
                pc = 0x1FD92C34;
                continue;
            }
            0x1FD92C34 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x14));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_sub(0x14)));
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_sub(4), (eax));
                pc = 0x1FD92C52;
                continue;
            }
            0x1FD92C3C => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = ecx.wrapping_add(4);
                self.m.w32(ecx, (ebx));
                ecx = self.m.r32(ebp.wrapping_sub(0x14));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                self.m.w32(eax.wrapping_sub(4), (ecx));
                pc = 0x1FD92C52;
                continue;
            }
            0x1FD92C52 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x14));
                ebx = ebx.wrapping_add(self.m.r32(ebp.wrapping_sub(0x14)));
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                eax = self.m.r32(eax.wrapping_add(0x24));
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x1FD92C69; continue; }
                pc = 0x1FD92C64;
                continue;
            }
            0x1FD92C64 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                self.m.w32(ebp.wrapping_sub(0x10), (eax));
                pc = 0x1FD92C69;
                continue;
            }
            0x1FD92C69 => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x1FD92C9D; continue; }
                pc = 0x1FD92C6F;
                continue;
            }
            0x1FD92C6F => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(ecx.wrapping_sub(4));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x1FD92C87; continue; }
                pc = 0x1FD92C79;
                continue;
            }
            0x1FD92C79 => {
                let addo = self.m.r32(ebp.wrapping_sub(0x10));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_sub(0x10)));
                fl_a = eax; fl_b = addo;
                let addo = self.m.r32(ebp.wrapping_sub(0x10));
                ebx = ebx.wrapping_add(self.m.r32(ebp.wrapping_sub(0x10)));
                fl_a = ebx; fl_b = addo;
                self.m.w32(ecx.wrapping_sub(4), (eax));
                pc = 0x1FD92D9C;
                continue;
            }
            0x1FD92C87 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = ecx.wrapping_add(4);
                self.m.w32(ecx, (ebx));
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                self.m.w32(eax.wrapping_sub(4), (ecx));
                pc = 0x1FD92C9D;
                continue;
            }
            0x1FD92C9D => {
                let addo = self.m.r32(ebp.wrapping_sub(0x10));
                ebx = ebx.wrapping_add(self.m.r32(ebp.wrapping_sub(0x10)));
                fl_a = ebx; fl_b = addo;
                pc = 0x1FD92D9C;
                continue;
            }
            0x1FD92CA5 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(edi); fl_b = ebx;
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x10));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x1FD92CBD; continue; }
                pc = 0x1FD92CB2;
                continue;
            }
            0x1FD92CB2 => {
                fl_a = edi; fl_b = 4;
                edi = edi.wrapping_sub(4);
                fl_a = self.m.r32(edi); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x1FD92CB2; continue; }
                pc = 0x1FD92CB9;
                continue;
            }
            0x1FD92CB9 => {
                fl_a = self.m.r32(edi); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x1FD92CC4; continue; }
                pc = 0x1FD92CBD;
                continue;
            }
            0x1FD92CBD => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(edi); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x1FD92CBD; continue; }
                pc = 0x1FD92CC4;
                continue;
            }
            0x1FD92CC4 => {
                edx = edi;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF);
                edx = !edx;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if fl_a == fl_b { pc = 0x1FD92CDC; continue; }
                pc = 0x1FD92CD9;
                continue;
            }
            0x1FD92CD9 => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                pc = 0x1FD92CDC;
                continue;
            }
            0x1FD92CDC => {
                edx = self.m.r32(edi);
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92CE4; continue; }
                pc = 0x1FD92CE2;
                continue;
            }
            0x1FD92CE2 => {
                edx = ecx;
                pc = 0x1FD92CE4;
                continue;
            }
            0x1FD92CE4 => {
                fl_a = edx; fl_b = self.m.r32(ebp.wrapping_sub(0x28));
                edx = edx.wrapping_sub(self.m.r32(ebp.wrapping_sub(0x28)));
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x1FD92D21; continue; }
                pc = 0x1FD92CF0;
                continue;
            }
            0x1FD92CF0 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x1FD92CF6; continue; }
                pc = 0x1FD92CF4;
                continue;
            }
            0x1FD92CF4 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x1FD92CF6;
                continue;
            }
            0x1FD92CF6 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(ecx.wrapping_sub(4));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x1FD92D10; continue; }
                pc = 0x1FD92D00;
                continue;
            }
            0x1FD92D00 => {
                { let v = ((self.m.r8(ebp.wrapping_sub(1)) as u32) ^ 1) as u8; self.m.w8(ebp.wrapping_sub(1), v); }
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_sub(4), (eax));
                pc = 0x1FD92D9A;
                continue;
            }
            0x1FD92D10 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = ecx.wrapping_add(4);
                self.m.w32(ecx, (ebx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                self.m.w32(eax.wrapping_sub(4), (edx));
                pc = 0x1FD92D21;
                continue;
            }
            0x1FD92D21 => {
                { let v = ((self.m.r8(ebp.wrapping_sub(1)) as u32) ^ 1) as u8; self.m.w8(ebp.wrapping_sub(1), v); }
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = 0;
                pc = 0x1FD92D9A;
                continue;
            }
            0x1FD92D27 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(edi); fl_b = ebx;
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x10));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x1FD92D3F; continue; }
                pc = 0x1FD92D34;
                continue;
            }
            0x1FD92D34 => {
                fl_a = edi; fl_b = 4;
                edi = edi.wrapping_sub(4);
                fl_a = self.m.r32(edi); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x1FD92D34; continue; }
                pc = 0x1FD92D3B;
                continue;
            }
            0x1FD92D3B => {
                fl_a = self.m.r32(edi); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x1FD92D46; continue; }
                pc = 0x1FD92D3F;
                continue;
            }
            0x1FD92D3F => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = self.m.r32(edi); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x1FD92D3F; continue; }
                pc = 0x1FD92D46;
                continue;
            }
            0x1FD92D46 => {
                edx = edi;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF);
                edx = !edx;
                edx = edx & 1;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                if fl_a == fl_b { pc = 0x1FD92D5E; continue; }
                pc = 0x1FD92D5B;
                continue;
            }
            0x1FD92D5B => {
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                pc = 0x1FD92D5E;
                continue;
            }
            0x1FD92D5E => {
                edx = self.m.r32(edi.wrapping_add(4));
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = edx; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92D6A; continue; }
                pc = 0x1FD92D68;
                continue;
            }
            0x1FD92D68 => {
                edx = ecx;
                pc = 0x1FD92D6A;
                continue;
            }
            0x1FD92D6A => {
                fl_a = (((self.m.r8(ebp.wrapping_sub(1)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x1FD92D9A; continue; }
                pc = 0x1FD92D70;
                continue;
            }
            0x1FD92D70 => {
                fl_a = ebx & ebx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x1FD92D76; continue; }
                pc = 0x1FD92D74;
                continue;
            }
            0x1FD92D74 => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x1FD92D76;
                continue;
            }
            0x1FD92D76 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(ecx.wrapping_sub(4));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x1FD92D89; continue; }
                pc = 0x1FD92D80;
                continue;
            }
            0x1FD92D80 => {
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_sub(4), (eax));
                pc = 0x1FD92D9A;
                continue;
            }
            0x1FD92D89 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = ecx.wrapping_add(4);
                self.m.w32(ecx, (ebx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebp.wrapping_sub(8), (eax));
                self.m.w32(eax.wrapping_sub(4), (edx));
                pc = 0x1FD92D9A;
                continue;
            }
            0x1FD92D9A => {
                ebx = edx;
                pc = 0x1FD92D9C;
                continue;
            }
            0x1FD92D9C => {
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_a = self.m.r32(eax.wrapping_add(0x24)); fl_b = ebx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x1FD92A2C; continue; }
                pc = 0x1FD92DA8;
                continue;
            }
            0x1FD92DA8 => {
                ecx = self.m.r32(ebp.wrapping_sub(8));
                eax = self.m.r32(ebp.wrapping_add(8));
                let addo = 4;
                { let v = (self.m.r32(ebp.wrapping_sub(8)).wrapping_add(4)); self.m.w32(ebp.wrapping_sub(8), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(8)); fl_b = addo;
                self.m.w32(ecx, (0x7530));
                ecx = self.m.r32(ebp.wrapping_sub(8));
                self.m.w32(ecx, (0x7530));
                self.m.w32(ecx.wrapping_add(4), (0x7530));
                esi = self.m.r32(eax.wrapping_add(0x24));
                edi = self.m.r32(eax.wrapping_add(0x14));
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                ecx = self.m.r32(ebp.wrapping_add(0xC));
                edx = ecx.wrapping_add(4);
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92DDF; continue; }
                pc = 0x1FD92DDD;
                continue;
            }
            0x1FD92DDD => {
                eax = esi;
                pc = 0x1FD92DDF;
                continue;
            }
            0x1FD92DDF => {
                self.m.w16(edx, ((eax & 0xFFFF)) as u16);
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edi); fl_b = 0x7530;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x1FD92E0C; continue; }
                pc = 0x1FD92DED;
                continue;
            }
            0x1FD92DED => {
                eax = edi.wrapping_add(4);
                ebx = self.m.r32(eax);
                fl_a = ebx; fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92DF8; continue; }
                pc = 0x1FD92DF6;
                continue;
            }
            0x1FD92DF6 => {
                ebx = esi;
                pc = 0x1FD92DF8;
                continue;
            }
            0x1FD92DF8 => {
                fl_a = (((ebx & 0xFFFF)) & 0xFFFF); fl_b = (((self.m.r16(edi) as u32)) & 0xFFFF);
                ebx = (ebx & !0xFFFF) | (((ebx & 0xFFFF).wrapping_sub((self.m.r16(edi) as u32))) & 0xFFFF);
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                self.m.w16(edx.wrapping_sub(2), ((ebx & 0xFFFF)) as u16);
                edi = eax;
                fl_a = self.m.r32(eax); fl_b = 0x7530;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x1FD92DED; continue; }
                pc = 0x1FD92E0C;
                continue;
            }
            0x1FD92E0C => {
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                eax = self.m.r32(ebp.wrapping_add(8));
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 2;
                edx = edx.wrapping_sub(2);
                self.m.w32(ecx, (edx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(eax.wrapping_add(0x10), (edx));
                self.m.w32(eax.wrapping_add(0x14), (ecx));
                eax = 1;
                pc = 0x1FD92E2A;
                continue;
            }
            0x1FD92E2A => {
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

    /// WA 0x1fd92e50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd92e50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD92E50, 0);
        let mut pc = 0x1FD92E50u32;
        loop {
            match pc {
            0x1FD92E50 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                edi = 1;
                edx = self.m.r32(ebp.wrapping_add(0xC));
                eax = self.m.r32(esi.wrapping_add(0x6B4));
                ecx = self.m.r32(edx);
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x6B0));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x6B0)));
                fl_a = ecx; fl_b = edi;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x1FD92EB4; continue; }
                pc = 0x1FD92E79;
                continue;
            }
            0x1FD92E79 => {
                edx = self.m.r32(edx.wrapping_add(0x10));
                eax = self.m.r32(esi.wrapping_add(0x6B8));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x6B0));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x6B0)));
                self.m.w32(ebp.wrapping_sub(8), (edx));
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(edx));
                eax = eax.wrapping_sub(1);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = edx;
                edx = edx.wrapping_sub(edx);
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ebp.wrapping_sub(4)) as u64; if d == 0 { return Err(Gap::Insn(0x1FD92E93)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ebx = eax;
                pc = 0x1FD92E98;
                continue;
            }
            0x1FD92E98 => {
                eax = edi.wrapping_add(ecx.wrapping_mul(1));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(ebp.wrapping_sub(8));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(4))); fl_b = ebx;
                if fl_a <= fl_b { pc = 0x1FD92EAE; continue; }
                pc = 0x1FD92EA9;
                continue;
            }
            0x1FD92EA9 => {
                edi = eax.wrapping_add(1);
                pc = 0x1FD92EB0;
                continue;
            }
            0x1FD92EAE => {
                ecx = eax;
                pc = 0x1FD92EB0;
                continue;
            }
            0x1FD92EB0 => {
                fl_a = ecx; fl_b = edi;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x1FD92E98; continue; }
                pc = 0x1FD92EB4;
                continue;
            }
            0x1FD92EB4 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = edx; fl_b = edx;
                edx = edx.wrapping_sub(edx);
                ecx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)).wrapping_sub(4));
                eax = eax.wrapping_mul(self.m.r32(ebp.wrapping_sub(4)));
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx) as u64; if d == 0 { return Err(Gap::Insn(0x1FD92EC4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x6B0));
                fl_a = edx; fl_b = edx;
                edx = edx.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ebp.wrapping_add(0xC));
                ebx = self.m.r32(ebp.wrapping_sub(4));
                self.m.w32(esi.wrapping_add(0x6B4), (ecx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                eax = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                eax = eax.wrapping_mul(self.m.r32(ebp.wrapping_sub(4)));
                { let n = ((edx as u64) << 32) | eax as u64; let d = self.m.r32(ecx) as u64; if d == 0 { return Err(Gap::Insn(0x1FD92EE6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x6B0)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x6B0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6B0)); fl_b = addo;
                pc = 0x1FD92EEE;
                continue;
            }
            0x1FD92EEE => {
                ecx = self.m.r32(esi.wrapping_add(0x6B0));
                fl_a = ecx; fl_b = 0x10000;
                if fl_a < fl_b { pc = 0x1FD92F1E; continue; }
                pc = 0x1FD92EFC;
                continue;
            }
            0x1FD92EFC => {
                fl_a = self.m.r32(esi.wrapping_add(0x6B8)); fl_b = 0x10000;
                { let v = (self.m.r32(esi.wrapping_add(0x6B8)).wrapping_sub(0x10000)); self.m.w32(esi.wrapping_add(0x6B8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6B4)); fl_b = 0x10000;
                { let v = (self.m.r32(esi.wrapping_add(0x6B4)).wrapping_sub(0x10000)); self.m.w32(esi.wrapping_add(0x6B4), v); }
                fl_a = ecx; fl_b = 0x10000;
                ecx = ecx.wrapping_sub(0x10000);
                self.m.w32(esi.wrapping_add(0x6B0), (ecx));
                pc = 0x1FD92F66;
                continue;
            }
            0x1FD92F1E => {
                fl_a = ecx; fl_b = 0x8000;
                if fl_a < fl_b { pc = 0x1FD92F56; continue; }
                pc = 0x1FD92F26;
                continue;
            }
            0x1FD92F26 => {
                eax = self.m.r32(esi.wrapping_add(0x6B4));
                fl_a = eax; fl_b = 0x18000;
                if fl_a > fl_b { pc = 0x1FD92F56; continue; }
                pc = 0x1FD92F33;
                continue;
            }
            0x1FD92F33 => {
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                self.m.w32(esi.wrapping_add(0x6B0), (ecx));
                self.m.w32(esi.wrapping_add(0x6B4), (eax));
                fl_a = self.m.r32(esi.wrapping_add(0x6B8)); fl_b = 0x8000;
                { let v = (self.m.r32(esi.wrapping_add(0x6B8)).wrapping_sub(0x8000)); self.m.w32(esi.wrapping_add(0x6B8), v); }
                pc = 0x1FD92F66;
                continue;
            }
            0x1FD92F56 => {
                fl_a = self.m.r32(esi.wrapping_add(0x6B4)); fl_b = 0x10000;
                if fl_a > fl_b { pc = 0x1FD93005; continue; }
                pc = 0x1FD92F66;
                continue;
            }
            0x1FD92F66 => {
                fl_c = ((self.m.r32(esi.wrapping_add(0x6B0)) as u64) >> (32 - 1)) as u32 & 1;
                { let v = (self.m.r32(esi.wrapping_add(0x6B0)).wrapping_shl(1 & 31)); self.m.w32(esi.wrapping_add(0x6B0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6B0)); fl_b = 0;
                fl_c = ((self.m.r32(esi.wrapping_add(0x6B4)) as u64) >> (32 - 1)) as u32 & 1;
                { let v = (self.m.r32(esi.wrapping_add(0x6B4)).wrapping_shl(1 & 31)); self.m.w32(esi.wrapping_add(0x6B4), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6B4)); fl_b = 0;
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x6C1)) as u32)) & 0xFF);
                fl_c = ((((eax & 0xFF)) & 0xFF) >> (1 - 1)) & 1;
                eax = (eax & !0xFF) | ((((((eax & 0xFF)) & 0xFF) >> (1 & 31))) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w8(esi.wrapping_add(0x6C1), ((eax & 0xFF)) as u8);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x1FD92FCF; continue; }
                pc = 0x1FD92F87;
                continue;
            }
            0x1FD92F87 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = eax;
                if fl_a < fl_b { pc = 0x1FD92FB5; continue; }
                pc = 0x1FD92F8F;
                continue;
            }
            0x1FD92F8F => {
                eax = self.m.r32(esi.wrapping_add(4));
                ecx = self.m.r32(esi.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esi);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD92F9F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd93056(&mut r) { self.gen_bt.push(0x1FD92F9F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92E50, 0x1FD92F9F);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x20), (eax));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x1FD92FFE; continue; }
                pc = 0x1FD92FA9;
                continue;
            }
            0x1FD92FA9 => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x1FD92FFE; continue; }
                pc = 0x1FD92FAE;
                continue;
            }
            0x1FD92FAE => {
                self.m.w32(esi.wrapping_add(0x1C), (0));
                pc = 0x1FD92FB5;
                continue;
            }
            0x1FD92FB5 => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                ecx = self.m.r32(esi.wrapping_add(0x18));
                ecx = (ecx & !0xFF) | (((self.m.r8(ecx.wrapping_add(eax.wrapping_mul(1))) as u32)) & 0xFF);
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                self.m.w8(esi.wrapping_add(0x6C0), ((ecx & 0xFF)) as u8);
                self.m.w8(esi.wrapping_add(0x6C1), (0x80) as u8);
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                pc = 0x1FD92FCF;
                continue;
            }
            0x1FD92FCF => {
                eax = (eax & !0xFF) | (((self.m.r8(esi.wrapping_add(0x6C0)) as u32)) & 0xFF);
                eax = (eax & !0xFF) | (((eax & 0xFF) & (self.m.r8(esi.wrapping_add(0x6C1)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                eax = 1;
                ebx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                pc = 0x1FD92FE5;
                continue;
            }
            0x1FD92FE5 => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x1FD93022; continue; }
                pc = 0x1FD92FEA;
                continue;
            }
            0x1FD92FEA => {
                eax = self.m.r32(esi.wrapping_add(0x6B8));
                ecx = ebx.wrapping_add(eax.wrapping_mul(2));
                self.m.w32(esi.wrapping_add(0x6B8), (ecx));
                pc = 0x1FD92EEE;
                continue;
            }
            0x1FD92FFE => {
                eax = 0xFFFFFFF9;
                pc = 0x1FD92FE5;
                continue;
            }
            0x1FD93005 => {
                eax = self.m.r32(ebp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(ecx.wrapping_add(edi.wrapping_mul(4)));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x1FD93015);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_1fd91fc0(&mut r) { self.gen_bt.push(0x1FD93015); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x1FD92E50, 0x1FD93015);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                eax = self.m.r32(ebp.wrapping_add(0x10));
                self.m.w32(eax, (esi));
                eax = 1;
                pc = 0x1FD93022;
                continue;
            }
            0x1FD93022 => {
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

    /// WA 0x1fd93038 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd93038(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD93038, 0);
        let mut pc = 0x1FD93038u32;
        loop {
            match pc {
            0x1FD93038 => {
                pc = self.m.r32(0x1FD9A1E4);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x1fd9303e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd9303e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD9303E, 0);
        let mut pc = 0x1FD9303Eu32;
        loop {
            match pc {
            0x1FD9303E => {
                pc = self.m.r32(0x1FD9A1E0);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x1fd9304a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd9304a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD9304A, 0);
        let mut pc = 0x1FD9304Au32;
        loop {
            match pc {
            0x1FD9304A => {
                pc = self.m.r32(0x1FD9A1D8);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x1fd93050 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd93050(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD93050, 0);
        let mut pc = 0x1FD93050u32;
        loop {
            match pc {
            0x1FD93050 => {
                pc = self.m.r32(0x1FD9A1D4);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x1fd93056 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd93056(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD93056, 0);
        let mut pc = 0x1FD93056u32;
        loop {
            match pc {
            0x1FD93056 => {
                pc = self.m.r32(0x1FD9A1D0);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x1fd9305c (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd9305c(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD9305C, 0);
        let mut pc = 0x1FD9305Cu32;
        loop {
            match pc {
            0x1FD9305C => {
                pc = self.m.r32(0x1FD9A1CC);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x1fd93062 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_1fd93062(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x1FD93062, 0);
        let mut pc = 0x1FD93062u32;
        loop {
            match pc {
            0x1FD93062 => {
                pc = self.m.r32(0x1FD9A1C8);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
