//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5180e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5180e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5180E0, 0);
        let mut pc = 0x5180E0u32;
        loop {
            match pc {
            0x5180E0 => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x518139; continue; }
                pc = 0x5180F4;
                continue;
            }
            0x5180F4 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x518190));
                continue;
            }
            0x5180FB => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518111);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518111); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5180E0, 0x518111);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x518139; continue; }
                pc = 0x518122;
                continue;
            }
            0x518122 => {
                ecx = (self.m.r8(eax.wrapping_add(0x5181AC)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x5181A0));
                continue;
            }
            0x518130 => {
                fl_a = self.m.r32(esp); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51818A; continue; }
                pc = 0x518139;
                continue;
            }
            0x518139 => {
                eax = self.m.r32(esi.wrapping_add(0x2A4));
                fl_a = eax & eax; fl_b = 0;
                edx = eax.wrapping_sub(1);
                self.m.w32(esi.wrapping_add(0x2A4), (edx));
                if fl_a != 0 { pc = 0x51818A; continue; }
                pc = 0x51814C;
                continue;
            }
            0x51814C => {
                fl_a = self.m.r32(esi.wrapping_add(0x2CC)); fl_b = 0;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                ecx = esi;
                if fl_a == fl_b { pc = 0x518173; continue; }
                pc = 0x51815C;
                continue;
            }
            0x51815C => {
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518160);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518160); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5180E0, 0x518160);
                fl_a = (((self.m.r8(esi.wrapping_add(0x33A)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x51818A; continue; }
                pc = 0x518169;
                continue;
            }
            0x518169 => {
                eax = esi;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51FD40;
                continue;
            }
            0x518173 => {
                { let v = 0x6B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518177);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518177); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5180E0, 0x518177);
                fl_a = (((self.m.r8(esi.wrapping_add(0x33A)) as u32)) & 0xFF); fl_b = ((3) & 0xFF);
                if (fl_a as u8 as i8) < (fl_b as u8 as i8) { pc = 0x51818A; continue; }
                pc = 0x518180;
                continue;
            }
            0x518180 => {
                eax = esi;
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51FD40;
                continue;
            }
            0x51818A => {
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51FD40 => {
                ecx = self.m.r32(eax.wrapping_add(0x24C));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0x4000;
                self.m.w8(eax.wrapping_add(0x33A), ((edx & 0xFF)) as u8);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51FD61; continue; }
                pc = 0x51FD56;
                continue;
            }
            0x51FD56 => {
                self.m.w32(eax.wrapping_add(0x24C), (0x8000));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51FD61 => {
                fl_a = ecx; fl_b = 0x8000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51FD83; continue; }
                pc = 0x51FD69;
                continue;
            }
            0x51FD69 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0xC000;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x8000;
                fl_a = edx; fl_b = 0;
                let addo = 0x8000;
                edx = edx.wrapping_add(0x8000);
                fl_a = edx; fl_b = addo;
                pc = 0x51FD83;
                continue;
            }
            0x51FD83 => {
                self.m.w32(eax.wrapping_add(0x24C), (edx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5181d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5181d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5181D0, 0);
        let mut pc = 0x5181D0u32;
        loop {
            match pc {
            0x5181D0 => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                if fl_a > fl_b { pc = 0x51822A; continue; }
                pc = 0x5181E6;
                continue;
            }
            0x5181E6 => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x518248));
                continue;
            }
            0x5181ED => {
                ecx = self.m.r32(eax.wrapping_add(0x34));
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x518211; continue; }
                pc = 0x5181F5;
                continue;
            }
            0x5181F5 => {
                ecx = self.m.r32(esi.wrapping_add(0x290));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x294));
                if fl_a != fl_b { pc = 0x518211; continue; }
                pc = 0x518203;
                continue;
            }
            0x518203 => {
                edx = self.m.r32(esi.wrapping_add(0x284));
                fl_a = edx; fl_b = self.m.r32(esi.wrapping_add(0x288));
                if fl_a == fl_b { pc = 0x51822A; continue; }
                pc = 0x518211;
                continue;
            }
            0x518211 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518217);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c060(&mut r) { self.gen_bt.push(0x518217); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5181D0, 0x518217);
                fl_a = edi; fl_b = eax;
                if fl_a == fl_b { pc = 0x51822A; continue; }
                pc = 0x51821B;
                continue;
            }
            0x51821B => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x18));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51822A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51822A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5181D0, 0x51822A);
                pc = 0x51822A;
                continue;
            }
            0x51822A => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51822E => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51822A; continue; }
                pc = 0x518239;
                continue;
            }
            0x518239 => {
                ecx = (self.m.r8(eax.wrapping_add(0x518260)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x518258));
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x518280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_518280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x518280, 0);
        let mut pc = 0x518280u32;
        loop {
            match pc {
            0x518280 => {
                eax = self.m.r32(ecx.wrapping_add(0x36C));
                edx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                fl_a = edx; fl_b = 3;
                if fl_a > fl_b { pc = 0x5182B1; continue; }
                pc = 0x518291;
                continue;
            }
            0x518291 => {
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x518310));
                continue;
            }
            0x518298 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x5182B1; continue; }
                pc = 0x5182A3;
                continue;
            }
            0x5182A3 => {
                eax = (self.m.r8(eax.wrapping_add(0x518328)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x518320));
                continue;
            }
            0x5182B1 => {
                eax = self.m.r32(ecx.wrapping_add(0x290));
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x294));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5182E2; continue; }
                pc = 0x5182BF;
                continue;
            }
            0x5182BF => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(ecx.wrapping_add(0x298)).wrapping_add(0xFFFFFFEC)); self.m.w32(ecx.wrapping_add(0x298), v); }
                fl_a = self.m.r32(ecx.wrapping_add(0x298)); fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x298)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51830C; continue; }
                pc = 0x5182CF;
                continue;
            }
            0x5182CF => {
                edx = self.m.r32(ecx);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x290), (eax));
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x69; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5182E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5182E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518280, 0x5182E1);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5182E2 => {
                fl_a = self.m.r32(ecx.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x518303; continue; }
                pc = 0x5182EB;
                continue;
            }
            0x5182EB => {
                edx = self.m.r32(ecx.wrapping_add(0x284));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0x288));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518303; continue; }
                pc = 0x5182F9;
                continue;
            }
            0x5182F9 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518302);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518302); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518280, 0x518302);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x518303 => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51830C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51830C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518280, 0x51830C);
                pc = 0x51830C;
                continue;
            }
            0x51830C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x518340 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_518340(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x518340, 0);
        let mut pc = 0x518340u32;
        loop {
            match pc {
            0x518340 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51834D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51834D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518340, 0x51834D);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x200; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51835F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51835F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518340, 0x51835F);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                ecx = ecx.wrapping_mul(0xFFFA0000);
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
                self.m.w32(esi.wrapping_add(0x90), (0));
                self.m.w32(esi.wrapping_add(0x94), (eax));
                if (fl_a as i32) >= 0 { pc = 0x5183B6; continue; }
                pc = 0x518391;
                continue;
            }
            0x518391 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x88));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = (((self.m.r16(esi.wrapping_add(0x86)) as u32) as u16 as i16 as i32) as u32);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5183B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5183B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518340, 0x5183B5);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5183B6;
                continue;
            }
            0x5183B6 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5183c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5183c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5183C0, 0);
        let mut pc = 0x5183C0u32;
        loop {
            match pc {
            0x5183C0 => {
                fl_a = esp; fl_b = 0x1C;
                esp = esp.wrapping_sub(0x1C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5183CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x5183CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5183C0, 0x5183CE);
                eax = self.m.r32(esi.wrapping_add(0x88));
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                ebp = self.m.r32(esi.wrapping_add(0x84));
                edx = self.m.r32(edx.wrapping_add(0xC));
                edi = self.m.r32(esi.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = esp.wrapping_add(0x28);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5183FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5183FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5183C0, 0x5183FF);
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x51842C; continue; }
                pc = 0x518403;
                continue;
            }
            0x518403 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0x11B;
                if fl_a == fl_b { pc = 0x51842C; continue; }
                pc = 0x51840D;
                continue;
            }
            0x51840D => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51841A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51841A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5183C0, 0x51841A);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x11B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51842C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51842C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5183C0, 0x51842C);
                pc = 0x51842C;
                continue;
            }
            0x51842C => {
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51845D; continue; }
                pc = 0x518435;
                continue;
            }
            0x518435 => {
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51845D; continue; }
                pc = 0x51843E;
                continue;
            }
            0x51843E => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51845D; continue; }
                pc = 0x518447;
                continue;
            }
            0x518447 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51845D; continue; }
                pc = 0x518450;
                continue;
            }
            0x518450 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x518644; continue; }
                pc = 0x51845D;
                continue;
            }
            0x51845D => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x518668; continue; }
                pc = 0x518465;
                continue;
            }
            0x518465 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx.wrapping_add(0x45F0), (ecx));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edi.wrapping_add(0x45F0));
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x45F0), (edx));
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(ebx.wrapping_add(0x45F0));
                { let v = 0x51E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi.wrapping_mul(0x19660D);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x3C6EF35F;
                edi = edi.wrapping_add(0x3C6EF35F);
                fl_a = edi; fl_b = addo;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                ecx = eax.wrapping_add(edx.wrapping_mul(4)).wrapping_sub(0x20000);
                self.m.w32(ebx.wrapping_add(0x45F0), (edi));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                ecx = ebp.wrapping_add(edi.wrapping_mul(4)).wrapping_sub(0x20000);
                eax = 0xE0000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51851F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x51851F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5183C0, 0x51851F);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(eax.wrapping_add(0x3C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ebx = (ebx & !0xFF) | (((self.m.r8(edi.wrapping_add(0x7E40)) as u32)) & 0xFF);
                eax = 0xB60B60B7;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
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
                edx = eax;
                ecx = eax;
                ebp = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                edi = self.m.r32(esi.wrapping_add(0x1A8));
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                ebp = ebp & 0x3F;
                fl_a = ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                fl_c = ((ebp as u64) >> (32 - 10)) as u32 & 1;
                ebp = ebp.wrapping_shl(0xA & 31);
                fl_a = ebp; fl_b = 0;
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax & 0x20;
                fl_a = eax; fl_b = 0;
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                ebx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                ebx = ebx & 0x10;
                fl_a = ebx; fl_b = 0;
                eax = eax | ebx;
                fl_a = eax; fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax | 0x20C4C;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                ebx = self.m.r32(esi.wrapping_add(0x36C));
                ecx = ecx.wrapping_mul(self.m.r32(ebx.wrapping_add(0x40)));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x99999999;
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
                edx = self.m.r32(esp.wrapping_add(0x28));
                eax = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x18));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                { let v = 0x4F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let addo = self.m.r32(esp.wrapping_add(0x28));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x28)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = ecx.wrapping_mul(self.m.r32(ebx.wrapping_add(0x40)));
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ebx.wrapping_add(0x38));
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
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_mul(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edi as u64) >> (32 - 19)) as u32 & 1;
                edi = edi.wrapping_shl(0x13 & 31);
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x4C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x4C)));
                fl_a = edi; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518642);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5193d0(&mut r) { self.gen_bt.push(0x518642); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5183C0, 0x518642);
                pc = 0x518668;
                continue;
            }
            0x518644 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x6A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51864F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51864F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5183C0, 0x51864F);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x5F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x518668; continue; }
                pc = 0x51865E;
                continue;
            }
            0x51865E => {
                self.m.w32(esi.wrapping_add(0x19C), (1));
                pc = 0x518668;
                continue;
            }
            0x518668 => {
                eax = self.m.r32(esi.wrapping_add(0x94));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x518695; continue; }
                pc = 0x518672;
                continue;
            }
            0x518672 => {
                edi = self.m.r32(esi.wrapping_add(0x88));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = (((self.m.r16(esi.wrapping_add(0x86)) as u32) as u16 as i16 as i32) as u32);
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518695);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518695); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5183C0, 0x518695);
                pc = 0x518695;
                continue;
            }
            0x518695 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5186a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5186a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5186A0, 0);
        let mut pc = 0x5186A0u32;
        loop {
            match pc {
            0x5186A0 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 3;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594)).wrapping_add(3)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5186DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5186DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5186A0, 0x5186DF);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x169; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5186F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5186F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5186A0, 0x5186F1);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                ecx = ecx.wrapping_mul(0x3E8);
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x27C), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x35;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x518767; continue; }
                pc = 0x518726;
                continue;
            }
            0x518726 => {
                fl_a = self.m.r32(esi.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x518767; continue; }
                pc = 0x51872F;
                continue;
            }
            0x51872F => {
                fl_a = self.m.r32(esi.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x518767; continue; }
                pc = 0x518738;
                continue;
            }
            0x518738 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x518767; continue; }
                pc = 0x518741;
                continue;
            }
            0x518741 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x518767; continue; }
                pc = 0x51874A;
                continue;
            }
            0x51874A => {
                fl_a = self.m.r32(esi.wrapping_add(0xB8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x518767; continue; }
                pc = 0x518753;
                continue;
            }
            0x518753 => {
                self.m.w32(esi.wrapping_add(0x90), (0));
                self.m.w32(esi.wrapping_add(0x94), (1));
                pc = 0x518767;
                continue;
            }
            0x518767 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x518770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_518770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x518770, 0);
        let mut pc = 0x518770u32;
        loop {
            match pc {
            0x518770 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x51878E; continue; }
                pc = 0x518783;
                continue;
            }
            0x518783 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10054; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51878E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x51878E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518770, 0x51878E);
                pc = 0x51878E;
                continue;
            }
            0x51878E => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518795);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x518795); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518770, 0x518795);
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(edi.wrapping_add(0x27C)).wrapping_add(0xFFFFFFEC)); self.m.w32(edi.wrapping_add(0x27C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x27C)); fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                ebp = self.m.r32(edi.wrapping_add(0x84));
                edx = self.m.r32(edi.wrapping_add(0x88));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = eax & 0xF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x50000;
                eax = (eax & !0xFF) | (((fl_a < fl_b) as u32) & 0xFF);
                fl_a = self.m.r32(edi.wrapping_add(0x33C)); fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5187E5; continue; }
                pc = 0x5187DD;
                continue;
            }
            0x5187DD => {
                self.m.w32(edi.wrapping_add(0x33C), (ebx));
                eax = (eax & !0xFF) | ((1) & 0xFF);
                pc = 0x5187E5;
                continue;
            }
            0x5187E5 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                esi = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(esi.wrapping_add(0xD984)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if fl_a == fl_b { pc = 0x518801; continue; }
                pc = 0x5187F7;
                continue;
            }
            0x5187F7 => {
                esi = self.m.r32(edi.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x18), (esi));
                pc = 0x518801;
                continue;
            }
            0x518801 => {
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5189E0; continue; }
                pc = 0x518809;
                continue;
            }
            0x518809 => {
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(edi.wrapping_add(0x1A8));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                eax = eax.wrapping_add(eax.wrapping_mul(2));
                fl_c = ((ecx as u64) >> (32 - 17)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x11 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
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
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518884);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518884); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518770, 0x518884);
                ecx = self.m.r32(edi.wrapping_add(0x36C));
                eax = self.m.r32(ecx.wrapping_add(0x40));
                ecx = self.m.r32(ecx.wrapping_add(0x3C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = eax;
                eax = 0xB60B60B7;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                eax = ecx;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1C60));
                let addo = 0x100;
                eax = eax.wrapping_add(0x100);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                edx = ecx;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = ecx;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                esi = eax;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                eax = ecx;
                ecx = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                esi = esi.wrapping_add(ebx);
                fl_a = esi; fl_b = addo;
                ebx = eax;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let addo = ecx;
                ebx = ebx.wrapping_add(ecx);
                fl_a = ebx; fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = (self.m.r8(edx.wrapping_add(0x7E40)) as u32);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x20;
                fl_a = edx; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = esi.wrapping_mul(self.m.r32(esp.wrapping_add(0x14)));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax & 0x10;
                fl_a = eax; fl_b = 0;
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx | 0x21C4C;
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x99999999;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                ecx = ecx & 0x100;
                fl_a = ecx; fl_b = 0;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x55; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = ecx & 0xFFFFFFFE;
                fl_a = ecx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = ecx.wrapping_mul(eax);
                let addo = self.m.r32(esp.wrapping_add(0x30));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x36C));
                edx = self.m.r32(ecx.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5189C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5193d0(&mut r) { self.gen_bt.push(0x5189C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518770, 0x5189C9);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5189DC; continue; }
                pc = 0x5189CD;
                continue;
            }
            0x5189CD => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x5CC));
                self.m.w32(edi.wrapping_add(0x33C), (edx));
                pc = 0x5189DC;
                continue;
            }
            0x5189DC => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5189E0;
                continue;
            }
            0x5189E0 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x518A26; continue; }
                pc = 0x5189E9;
                continue;
            }
            0x5189E9 => {
                ecx = self.m.r32(edi.wrapping_add(0x34));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0xDC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x80000;
                edx = edx.wrapping_add(0x80000);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518A0C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x518A0C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518770, 0x518A0C);
                fl_a = eax & eax; fl_b = 0;
                eax = self.m.r32(edi.wrapping_add(0x3B0));
                ecx = edi;
                if fl_a == 0 { pc = 0x518A1F; continue; }
                pc = 0x518A18;
                continue;
            }
            0x518A18 => {
                esi = 0x10000;
                pc = 0x518A21;
                continue;
            }
            0x518A1F => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x518A21;
                continue;
            }
            0x518A21 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518A26);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c80(&mut r) { self.gen_bt.push(0x518A26); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518770, 0x518A26);
                pc = 0x518A26;
                continue;
            }
            0x518A26 => {
                fl_a = self.m.r32(edi.wrapping_add(0x27C)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x518A3A; continue; }
                pc = 0x518A2F;
                continue;
            }
            0x518A2F => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518A3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518A3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518770, 0x518A3A);
                pc = 0x518A3A;
                continue;
            }
            0x518A3A => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x518a50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_518a50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x518A50, 0);
        let mut pc = 0x518A50u32;
        loop {
            match pc {
            0x518A50 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x38));
                self.m.w32(esi.wrapping_add(0x278), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518A75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518A75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518A50, 0x518A75);
                eax = self.m.r32(esi.wrapping_add(0x24C));
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x1C));
                eax = eax.wrapping_mul(4).wrapping_add(0x8000);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = 0xE1;
                fl_a = edi; fl_b = eax;
                edi = edi.wrapping_sub(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518A9A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518A9A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518A50, 0x518A9A);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x30);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518AB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cb60(&mut r) { self.gen_bt.push(0x518AB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518A50, 0x518AB6);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                edi = self.m.r32(esi.wrapping_add(0x88));
                edx = self.m.r32(eax.wrapping_add(0x77C0));
                ebx = self.m.r32(eax.wrapping_add(0x77C4));
                ebp = self.m.r32(eax.wrapping_add(0x24));
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 16)) as u32 & 1;
                ebx = ebx.wrapping_shl(0x10 & 31);
                fl_a = ebx; fl_b = 0;
                fl_a = (((self.m.r8(ebp.wrapping_add(0xD94B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x518B23; continue; }
                pc = 0x518AEF;
                continue;
            }
            0x518AEF => {
                fl_a = ecx; fl_b = 0x180000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518AFC; continue; }
                pc = 0x518AF7;
                continue;
            }
            0x518AF7 => {
                ecx = 0x180000;
                pc = 0x518AFC;
                continue;
            }
            0x518AFC => {
                eax = edx.wrapping_sub(0x180000);
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x518B08; continue; }
                pc = 0x518B06;
                continue;
            }
            0x518B06 => {
                ecx = eax;
                pc = 0x518B08;
                continue;
            }
            0x518B08 => {
                fl_a = edi; fl_b = 0x180000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518B15; continue; }
                pc = 0x518B10;
                continue;
            }
            0x518B10 => {
                edi = 0x180000;
                pc = 0x518B15;
                continue;
            }
            0x518B15 => {
                eax = ebx.wrapping_sub(0x180000);
                fl_a = edi; fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x518B39; continue; }
                pc = 0x518B1F;
                continue;
            }
            0x518B1F => {
                edi = eax;
                pc = 0x518B39;
                continue;
            }
            0x518B23 => {
                fl_a = self.m.r32(eax.wrapping_add(0x777C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x518B39; continue; }
                pc = 0x518B2C;
                continue;
            }
            0x518B2C => {
                fl_a = edi; fl_b = 0x180000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518B39; continue; }
                pc = 0x518B34;
                continue;
            }
            0x518B34 => {
                edi = 0x180000;
                pc = 0x518B39;
                continue;
            }
            0x518B39 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518B3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x518B3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518A50, 0x518B3F);
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x90), (eax));
                self.m.w32(esi.wrapping_add(0x94), (ecx));
                self.m.w32(esi.wrapping_add(0x98), (0));
                esi = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD92C)) as u32)) & 0xFF); fl_b = ((0x14) & 0xFF);
                if fl_a >= fl_b { pc = 0x518B76; continue; }
                pc = 0x518B6C;
                continue;
            }
            0x518B6C => {
                self.m.w32(esi.wrapping_add(0x72E8), (1));
                pc = 0x518B76;
                continue;
            }
            0x518B76 => {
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

    /// WA 0x518b80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_518b80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x518B80, 0);
        let mut pc = 0x518B80u32;
        loop {
            match pc {
            0x518B80 => {
                eax = self.m.r32(esi);
                fl_a = eax; fl_b = 0xFFFF8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518B91; continue; }
                pc = 0x518B89;
                continue;
            }
            0x518B89 => {
                self.m.w32(esi, (0xFFFF0000));
                pc = 0x518BA6;
                continue;
            }
            0x518B91 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0x10000;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esi, (ecx));
                pc = 0x518BA6;
                continue;
            }
            0x518BA6 => {
                eax = self.m.r32(edi);
                fl_a = eax; fl_b = 0xFFFF8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518BB7; continue; }
                pc = 0x518BAF;
                continue;
            }
            0x518BAF => {
                self.m.w32(edi, (0xFFFF0000));
                pc = 0x518BCC;
                continue;
            }
            0x518BB7 => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                edx = (edx & !0xFF) | ((((fl_a as i32) <= (fl_b as i32)) as u32) & 0xFF);
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                edx = edx & 0x10000;
                fl_a = edx; fl_b = 0;
                self.m.w32(edi, (edx));
                pc = 0x518BCC;
                continue;
            }
            0x518BCC => {
                eax = self.m.r32(esi);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x518C02; continue; }
                pc = 0x518BD2;
                continue;
            }
            0x518BD2 => {
                ecx = self.m.r32(edi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x518C02; continue; }
                pc = 0x518BD8;
                continue;
            }
            0x518BD8 => {
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                ecx = ecx.wrapping_add(ecx.wrapping_mul(2));
                self.m.w32(esi, (eax));
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (ecx));
                pc = 0x518C02;
                continue;
            }
            0x518C02 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x518c10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_518c10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x518C10, 0);
        let mut pc = 0x518C10u32;
        loop {
            match pc {
            0x518C10 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x44);
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518C37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cb60(&mut r) { self.gen_bt.push(0x518C37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518C37);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x3C;
                eax = self.m.r32(ebx.wrapping_add(0x84));
                ebp = self.m.r32(ebx.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518C64; continue; }
                pc = 0x518C56;
                continue;
            }
            0x518C56 => {
                { let v = (self.m.r32(esp.wrapping_add(0x34)) & 0xFFFF0000); self.m.w32(esp.wrapping_add(0x34), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = 0;
                ebp = ebp & 0xFFFF0000;
                fl_a = ebp; fl_b = 0;
                pc = 0x518C64;
                continue;
            }
            0x518C64 => {
                edi = esp.wrapping_add(0x18);
                esi = esp.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518C71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_518b80(&mut r) { self.gen_bt.push(0x518C71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518C71);
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518C78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x518C78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518C78);
                esi = self.m.r32(esp.wrapping_add(0x1C));
                edi = self.m.r32(esp.wrapping_add(0x18));
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x1999;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x518CA4; continue; }
                pc = 0x518C8E;
                continue;
            }
            0x518C8E => {
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x1999;
                self.m.w32(esp.wrapping_add(0x14), (5));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518CAC; continue; }
                pc = 0x518CA4;
                continue;
            }
            0x518CA4 => {
                self.m.w32(esp.wrapping_add(0x14), (4));
                pc = 0x518CAC;
                continue;
            }
            0x518CAC => {
                eax = self.m.r32(ebx.wrapping_add(0x278));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x518CCB; continue; }
                pc = 0x518CB6;
                continue;
            }
            0x518CB6 => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x278), (eax));
                if (fl_a as i32) >= 0 { pc = 0x518CCB; continue; }
                pc = 0x518CC1;
                continue;
            }
            0x518CC1 => {
                self.m.w32(ebx.wrapping_add(0x278), (0));
                pc = 0x518CCB;
                continue;
            }
            0x518CCB => {
                fl_a = self.m.r32(ebx.wrapping_add(0x278)); fl_b = 0;
                if fl_a == fl_b { pc = 0x518CF4; continue; }
                pc = 0x518CD4;
                continue;
            }
            0x518CD4 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = ebp;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x38));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518CF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518CF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518CF4);
                pc = 0x518CF4;
                continue;
            }
            0x518CF4 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x34));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebp;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (edx));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518D20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518D20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518D20);
                fl_a = self.m.r32(ebx.wrapping_add(0x278)); fl_b = 0;
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                if fl_a != fl_b { pc = 0x518D7C; continue; }
                pc = 0x518D31;
                continue;
            }
            0x518D31 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1B9;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x518D7C; continue; }
                pc = 0x518D43;
                continue;
            }
            0x518D43 => {
                ecx = self.m.r32(eax.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518D5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518D5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518D5C);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518D78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x518D78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518D78);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                pc = 0x518D7C;
                continue;
            }
            0x518D7C => {
                eax = self.m.r32(esp.wrapping_add(0x34));
                fl_c = ((esi as u64) >> (32 - 4)) as u32 & 1;
                esi = esi.wrapping_shl(4 & 31);
                fl_a = esi; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 4)) as u32 & 1;
                edi = edi.wrapping_shl(4 & 31);
                fl_a = edi; fl_b = 0;
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                let addo = edi;
                ebp = ebp.wrapping_add(edi);
                fl_a = ebp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x28), (esi));
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esi = ebx;
                self.m.w32(esp.wrapping_add(0x38), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518DA0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x518DA0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518DA0);
                eax = self.m.r32(ebx.wrapping_add(0x36C));
                eax = self.m.r32(eax.wrapping_add(0x4C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0xB60B60B7;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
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
                esi = eax;
                ecx = eax;
                edi = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = (edx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF);
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esi = esi & 0x3F;
                fl_a = esi; fl_b = 0;
                edi = edi & 0x3F;
                fl_a = edi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 10)) as u32 & 1;
                esi = esi.wrapping_shl(0xA & 31);
                fl_a = esi; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 10)) as u32 & 1;
                edi = edi.wrapping_shl(0xA & 31);
                fl_a = edi; fl_b = 0;
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax & 0x20;
                fl_a = eax; fl_b = 0;
                fl_a = (((edx & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x10;
                fl_a = edx; fl_b = 0;
                eax = eax | edx;
                fl_a = eax; fl_b = 0;
                eax = eax | 0x20C4C;
                fl_a = eax; fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x28));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x28)));
                { let v = 0x4F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(ebx.wrapping_add(0x36C));
                esi = self.m.r32(eax.wrapping_add(0x48));
                ecx = ecx.wrapping_mul(esi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x99999999;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x28));
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x2C)));
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = ecx.wrapping_mul(esi);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = self.m.r32(esp.wrapping_add(0x4C));
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(ebx.wrapping_add(0x1A8)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x180000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x180000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518ECD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5193d0(&mut r) { self.gen_bt.push(0x518ECD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518ECD);
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x518F33; continue; }
                pc = 0x518ED4;
                continue;
            }
            0x518ED4 => {
                fl_a = esi; fl_b = 0xFE000000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x518EE4; continue; }
                pc = 0x518EDC;
                continue;
            }
            0x518EDC => {
                fl_a = ebp; fl_b = 0xFE000000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x518EEE; continue; }
                pc = 0x518EE4;
                continue;
            }
            0x518EE4 => {
                self.m.w32(esp.wrapping_add(0x18), (1));
                pc = 0x518F33;
                continue;
            }
            0x518EEE => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x3C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x518F19; continue; }
                pc = 0x518EFD;
                continue;
            }
            0x518EFD => {
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                let addo = 0xFE000000;
                esi = esi.wrapping_add(0xFE000000);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = eax;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                pc = 0x518F33;
                continue;
            }
            0x518F19 => {
                edx = self.m.r32(eax.wrapping_add(0x77C0));
                let addo = 0x200;
                edx = edx.wrapping_add(0x200);
                fl_a = edx; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                fl_a = esi; fl_b = edx;
                eax = (eax & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                pc = 0x518F33;
                continue;
            }
            0x518F33 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx.wrapping_add(0x45F0), (ecx));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(esi.wrapping_add(0x45F0));
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x45F0), (edx));
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(edi.wrapping_add(0x45F0));
                { let v = 0x51E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = esi.wrapping_mul(0x19660D);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                let addo = 0x3C6EF35F;
                esi = esi.wrapping_add(0x3C6EF35F);
                fl_a = esi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x45F0), (esi));
                edi = self.m.r32(esp.wrapping_add(0x4C));
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                ecx = ebp.wrapping_add(edx.wrapping_mul(4));
                esi = esi & 0xFFFF;
                fl_a = esi; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(esi.wrapping_mul(4));
                eax = 0x80000;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x518FE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x518FE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x518FE8);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5E0));
                ecx = ebp;
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x519041; continue; }
                pc = 0x518FFD;
                continue;
            }
            0x518FFD => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0;
                if fl_a == fl_b { pc = 0x519013; continue; }
                pc = 0x519004;
                continue;
            }
            0x519004 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1B9;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519041; continue; }
                pc = 0x519013;
                continue;
            }
            0x519013 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = self.m.r32(ebx);
                self.m.w32(ebx.wrapping_add(0x90), (eax));
                eax = self.m.r32(edx.wrapping_add(0x38));
                self.m.w32(ebx.wrapping_add(0x94), (ecx));
                { let v = 0x85; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519035);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519035); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x519035);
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
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x519041 => {
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51907B; continue; }
                pc = 0x519048;
                continue;
            }
            0x519048 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x100));
                ecx = ecx.wrapping_mul(0x51C);
                edx = edx.wrapping_mul(0x9C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x40E4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51907B; continue; }
                pc = 0x51906C;
                continue;
            }
            0x51906C => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51907B => {
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x36C));
                edx = self.m.r32(ecx.wrapping_add(0x3C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519099);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x519099); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x519099);
                eax = self.m.r32(ebx.wrapping_add(0x100));
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = eax.wrapping_mul(0x9C);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5190CA; continue; }
                pc = 0x5190C1;
                continue;
            }
            0x5190C1 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5190CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f580(&mut r) { self.gen_bt.push(0x5190CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x5190CA);
                pc = 0x5190CA;
                continue;
            }
            0x5190CA => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xBB8);
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x519111; continue; }
                pc = 0x5190E6;
                continue;
            }
            0x5190E6 => {
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x69F;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5190F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x5190F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x5190F4);
                ecx = self.m.r32(ebx.wrapping_add(0x10C));
                edx = ebx.wrapping_add(0x2F0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xFFFFFFFD;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519111);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x519111); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x519111);
                pc = 0x519111;
                continue;
            }
            0x519111 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x87; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51911F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51911F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x51911F);
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51912A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51912A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x518C10, 0x51912A);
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
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x519140 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_519140(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x519140, 0);
        let mut pc = 0x519140u32;
        loop {
            match pc {
            0x519140 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61352B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x430;
                esp = esp.wrapping_sub(0x430);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                ecx = self.m.r32(ebx.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51917E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51917E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x51917E);
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5191A4; continue; }
                pc = 0x519188;
                continue;
            }
            0x519188 => {
                eax = 1;
                ecx = self.m.r32(esp.wrapping_add(0x43C));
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
            0x5191A4 => {
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                edx = self.m.r32(ebx.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5191C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5191C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x5191C3);
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x14), (0x14));
                pc = 0x5191D0;
                continue;
            }
            0x5191D0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                edi = eax;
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
                self.m.w32(esp.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519234);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x519234); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x519234);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519243);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x519243); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x519243);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x444), (0));
                if fl_a == 0 { pc = 0x519287; continue; }
                pc = 0x519259;
                continue;
            }
            0x519259 => {
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = self.m.r32(ebx.wrapping_add(0x36C));
                edx = self.m.r32(ecx.wrapping_add(0x38));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = eax; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = ((edi as u64) >> (32 - 4)) as u32 & 1;
                edi = edi.wrapping_shl(4 & 31);
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x18));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x18)));
                fl_a = edi; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x30));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519287);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554750(&mut r) { self.gen_bt.push(0x519287); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x519287);
                pc = 0x519287;
                continue;
            }
            0x519287 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0x14), v); }
                self.m.w32(esp.wrapping_add(0x444), (0xFFFFFFFF));
                if fl_a != fl_b { pc = 0x5191D0; continue; }
                pc = 0x51929D;
                continue;
            }
            0x51929D => {
                eax = self.m.r32(ebx.wrapping_add(0x100));
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = eax.wrapping_mul(0x9C);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5192D0; continue; }
                pc = 0x5192C5;
                continue;
            }
            0x5192C5 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5192D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50f580(&mut r) { self.gen_bt.push(0x5192D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x5192D0);
                pc = 0x5192D0;
                continue;
            }
            0x5192D0 => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xBB8);
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x766)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x519317; continue; }
                pc = 0x5192EC;
                continue;
            }
            0x5192EC => {
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x69F;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5192FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ec70(&mut r) { self.gen_bt.push(0x5192FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x5192FA);
                ecx = self.m.r32(ebx.wrapping_add(0x10C));
                edx = ebx.wrapping_add(0x2F0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xFFFFFFFD;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519317);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5480f0(&mut r) { self.gen_bt.push(0x519317); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x519317);
                pc = 0x519317;
                continue;
            }
            0x519317 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(ebx.wrapping_add(0x36C));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = self.m.r32(edx.wrapping_add(0x3C));
                edx = self.m.r32(ebx.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                esi = 1;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                self.m.w32(esp.wrapping_add(0x3C), (0x64));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                self.m.w32(esp.wrapping_add(0x44), (esi));
                self.m.w32(esp.wrapping_add(0x48), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x519391; continue; }
                pc = 0x51935D;
                continue;
            }
            0x51935D => {
                pc = 0x519360;
                continue;
            }
            0x519360 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0x14;
                if fl_a != fl_b { pc = 0x51936C; continue; }
                pc = 0x519366;
                continue;
            }
            0x519366 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x519374; continue; }
                pc = 0x51936C;
                continue;
            }
            0x51936C => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x519360; continue; }
                pc = 0x519372;
                continue;
            }
            0x519372 => {
                pc = 0x519391;
                continue;
            }
            0x519374 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x519391; continue; }
                pc = 0x51937B;
                continue;
            }
            0x51937B => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x30);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519391);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519391); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x519391);
                pc = 0x519391;
                continue;
            }
            0x519391 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x87; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51939F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51939F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x51939F);
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5193A9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5193A9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519140, 0x5193A9);
                ecx = self.m.r32(esp.wrapping_add(0x43C));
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

    /// WA 0x5193d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5193d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5193D0, 0);
        let mut pc = 0x5193D0u32;
        loop {
            match pc {
            0x5193D0 => {
                fl_a = esp; fl_b = 0x418;
                esp = esp.wrapping_sub(0x418);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.m.r32(esp.wrapping_add(0x44C)) & 0xFFFFFFFD); self.m.w32(esp.wrapping_add(0x44C), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x44C)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x428));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0xD924;
                ecx = ecx.wrapping_add(0xD924);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0x51C);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x462C));
                eax = self.m.r32(eax.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x519420;
                continue;
            }
            0x519420 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51952E; continue; }
                pc = 0x519428;
                continue;
            }
            0x519428 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                ebp = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x519420; continue; }
                pc = 0x519435;
                continue;
            }
            0x519435 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x519439;
                continue;
            }
            0x519439 => {
                self.m.w8(esp.wrapping_add(0x13), (0) as u8);
                pc = 0x51943E;
                continue;
            }
            0x51943E => {
                eax = self.m.r32(ebp.wrapping_add(0x30));
                ecx = eax;
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x458));
                fl_a = ecx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x519684; continue; }
                pc = 0x519459;
                continue;
            }
            0x519459 => {
                fl_a = self.m.r32(esp.wrapping_add(0x45C)); fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0x84));
                ecx = self.m.r32(ebp.wrapping_add(0x88));
                if fl_a == fl_b { pc = 0x5194C7; continue; }
                pc = 0x51946F;
                continue;
            }
            0x51946F => {
                fl_a = ebp; fl_b = esi;
                if fl_a == fl_b { pc = 0x519684; continue; }
                pc = 0x519477;
                continue;
            }
            0x519477 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = (((self.m.r8(ebx.wrapping_add(0x3F)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a < fl_b { pc = 0x519486; continue; }
                pc = 0x519481;
                continue;
            }
            0x519481 => {
                fl_a = eax; fl_b = 5;
                if fl_a == fl_b { pc = 0x5194C7; continue; }
                pc = 0x519486;
                continue;
            }
            0x519486 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x90)); fl_b = 0;
                if fl_a != fl_b { pc = 0x519684; continue; }
                pc = 0x519493;
                continue;
            }
            0x519493 => {
                fl_a = self.m.r32(ebp.wrapping_add(0x94)); fl_b = 0;
                if fl_a != fl_b { pc = 0x519684; continue; }
                pc = 0x5194A0;
                continue;
            }
            0x5194A0 => {
                fl_a = self.m.r32(ebp.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x519684; continue; }
                pc = 0x5194AD;
                continue;
            }
            0x5194AD => {
                fl_a = self.m.r32(ebp.wrapping_add(0xB4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x519684; continue; }
                pc = 0x5194BA;
                continue;
            }
            0x5194BA => {
                fl_a = self.m.r32(ebp.wrapping_add(0xB8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x519684; continue; }
                pc = 0x5194C7;
                continue;
            }
            0x5194C7 => {
                eax = self.m.r32(esp.wrapping_add(0x430));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x438));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519684; continue; }
                pc = 0x5194E4;
                continue;
            }
            0x5194E4 => {
                eax = self.m.r32(esp.wrapping_add(0x434));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = eax;
                edi = edi ^ edx;
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = edx;
                edi = edi.wrapping_sub(edx);
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x43C));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519680; continue; }
                pc = 0x519501;
                continue;
            }
            0x519501 => {
                edx = self.m.r32(ebp);
                eax = self.m.r32(edx.wrapping_add(0x48));
                ecx = ebp;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51950B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51950B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5193D0, 0x51950B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x519558; continue; }
                pc = 0x51950F;
                continue;
            }
            0x51950F => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x462C)); fl_b = edx;
                if fl_a != fl_b { pc = 0x519549; continue; }
                pc = 0x519525;
                continue;
            }
            0x519525 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x38)) as u32)) & 0xFF);
                pc = 0x519550;
                continue;
            }
            0x51952E => {
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                if fl_a != 0 { pc = 0x519439; continue; }
                pc = 0x51953A;
                continue;
            }
            0x51953A => {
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
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0x38);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x519549 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x39)) as u32)) & 0xFF);
                pc = 0x519550;
                continue;
            }
            0x519550 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                if fl_a >= fl_b { pc = 0x519680; continue; }
                pc = 0x519558;
                continue;
            }
            0x519558 => {
                fl_a = self.m.r32(esp.wrapping_add(0x45C)); fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x44C));
                eax = self.m.r32(esp.wrapping_add(0x430));
                ecx = self.m.r32(esp.wrapping_add(0x434));
                self.m.w32(esp.wrapping_add(0x20), (edx));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                self.m.w32(esp.wrapping_add(0x28), (ecx));
                if fl_a != fl_b { pc = 0x5195E1; continue; }
                pc = 0x519583;
                continue;
            }
            0x519583 => {
                edx = self.m.r32(esp.wrapping_add(0x438));
                eax = self.m.r32(esp.wrapping_add(0x43C));
                ecx = edi.wrapping_add(ebx.wrapping_mul(1));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                esi = edx.wrapping_add(eax.wrapping_mul(1));
                fl_a = ecx; fl_b = 4;
                ecx = ecx.wrapping_sub(4);
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                fl_a = ecx; fl_b = 4;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5195A7; continue; }
                pc = 0x5195A5;
                continue;
            }
            0x5195A5 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5195A7;
                continue;
            }
            0x5195A7 => {
                eax = esi;
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x440)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5195B4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                esi = self.m.r32(esp.wrapping_add(0x42C));
                fl_a = ebp; fl_b = esi;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                if fl_a != fl_b { pc = 0x5195EC; continue; }
                pc = 0x5195C5;
                continue;
            }
            0x5195C5 => {
                edx = self.m.r32(esp.wrapping_add(0x444));
                eax = self.m.r32(esp.wrapping_add(0x448));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                pc = 0x519602;
                continue;
            }
            0x5195E1 => {
                ecx = self.m.r32(esp.wrapping_add(0x440));
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                pc = 0x5195EC;
                continue;
            }
            0x5195EC => {
                ecx = self.m.r32(esp.wrapping_add(0x444));
                edx = self.m.r32(esp.wrapping_add(0x448));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                pc = 0x519602;
                continue;
            }
            0x519602 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                self.m.w32(esp.wrapping_add(0x38), (eax));
                edx = self.m.r32(ebp);
                edx = self.m.r32(edx.wrapping_add(8));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519623);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519623); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5193D0, 0x519623);
                eax = self.m.r32(esp.wrapping_add(0x450));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51963F; continue; }
                pc = 0x51962E;
                continue;
            }
            0x51962E => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51963F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51963F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5193D0, 0x51963F);
                pc = 0x51963F;
                continue;
            }
            0x51963F => {
                eax = self.m.r32(esp.wrapping_add(0x454));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51967B; continue; }
                pc = 0x51964A;
                continue;
            }
            0x51964A => {
                ecx = self.m.r32(esp.wrapping_add(0x430));
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x440));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x80000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519674);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x519674); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5193D0, 0x519674);
                esi = self.m.r32(esp.wrapping_add(0x42C));
                pc = 0x51967B;
                continue;
            }
            0x51967B => {
                self.m.w8(esp.wrapping_add(0x13), (1) as u8);
                pc = 0x519680;
                continue;
            }
            0x519680 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x519684;
                continue;
            }
            0x519684 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x528));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x519695;
                continue;
            }
            0x519695 => {
                fl_a = edi; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5196AF; continue; }
                pc = 0x519699;
                continue;
            }
            0x519699 => {
                edx = self.m.r32(eax.wrapping_add(0xC));
                ebp = self.m.r32(edx.wrapping_add(edi.wrapping_mul(4)));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x519695; continue; }
                pc = 0x5196A6;
                continue;
            }
            0x5196A6 => {
                self.m.w32(esp.wrapping_add(0x14), (edi));
                pc = 0x51943E;
                continue;
            }
            0x5196AF => {
                fl_a = ebp & ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                if fl_a != 0 { pc = 0x51943E; continue; }
                pc = 0x5196BB;
                continue;
            }
            0x5196BB => {
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF);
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
                esp = esp.wrapping_add(0x38);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5196d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5196d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5196D0, 0);
        let mut pc = 0x5196D0u32;
        loop {
            match pc {
            0x5196D0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594)).wrapping_add(1)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519712);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519712); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5196D0, 0x519712);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x1A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519724);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519724); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5196D0, 0x519724);
                self.m.w32(esi.wrapping_add(0x18C), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519733);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x519733); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5196D0, 0x519733);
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

    /// WA 0x519740 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_519740(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x519740, 0);
        let mut pc = 0x519740u32;
        loop {
            match pc {
            0x519740 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ebx = self.m.r32(esi.wrapping_add(0x18C));
                let addo = 0x28F;
                ebx = ebx.wrapping_add(0x28F);
                fl_a = ebx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x18C)); fl_b = 0x8000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5197B4; continue; }
                pc = 0x51975C;
                continue;
            }
            0x51975C => {
                fl_a = ebx; fl_b = 0x8000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5197B4; continue; }
                pc = 0x519764;
                continue;
            }
            0x519764 => {
                ecx = self.m.r32(esi.wrapping_add(0x2E0));
                eax = self.m.r32(esi.wrapping_add(0x190));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esi.wrapping_add(0x34));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x2E4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x34), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519784);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x519784); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519740, 0x519784);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x34), (ebp));
                self.m.w32(esi.wrapping_add(0x198), (eax));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x5F;
                self.m.w32(esi.wrapping_add(0x1AC), (eax));
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x19C), (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5197B2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x5197B2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519740, 0x5197B2);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5197B4;
                continue;
            }
            0x5197B4 => {
                fl_a = ebx; fl_b = 0x10000;
                self.m.w32(esi.wrapping_add(0x18C), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5197CD; continue; }
                pc = 0x5197C2;
                continue;
            }
            0x5197C2 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5197CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5197CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519740, 0x5197CD);
                pc = 0x5197CD;
                continue;
            }
            0x5197CD => {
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

    /// WA 0x5197d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5197d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5197D0, 0);
        let mut pc = 0x5197D0u32;
        loop {
            match pc {
            0x5197D0 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = self.m.r32(edi.wrapping_add(0x258)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x5199A3; continue; }
                pc = 0x5197E3;
                continue;
            }
            0x5197E3 => {
                eax = self.m.r32(edi.wrapping_add(0x84));
                self.m.w32(0x8B1470, (eax));
                ecx = self.m.r32(edi.wrapping_add(0x88));
                self.m.w32(0x8B1474, (ecx));
                ecx = self.m.r32(edi.wrapping_add(0x264));
                eax = ecx;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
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
                esi = eax;
                edx = ecx;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                ebx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(edi.wrapping_add(0x2C));
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                ebp = eax;
                eax = 0x140000;
                { let p = (eax as i32 as i64) * (self.m.r32(edx.wrapping_add(0x8150)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                let addo = self.m.r32(edi.wrapping_add(0x324));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(0x324)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esi;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                ebx = eax;
                let addo = self.m.r32(0x8B1470);
                ebx = ebx.wrapping_add(self.m.r32(0x8B1470));
                fl_a = ebx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebp;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(0x8B1474);
                ecx = eax;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(0x8B147C, (ebx));
                self.m.w32(0x8B1480, (ecx));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x11F;
                self.m.w8(esp.wrapping_add(0xF), (0) as u8);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x519947; continue; }
                pc = 0x5198CB;
                continue;
            }
            0x5198CB => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5198F4; continue; }
                pc = 0x5198CF;
                continue;
            }
            0x5198CF => {
                fl_a = ebx; fl_b = self.m.r32(0x8B1470);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5198F4; continue; }
                pc = 0x5198D7;
                continue;
            }
            0x5198D7 => {
                eax = 0x7FFFFFFF;
                fl_a = eax; fl_b = self.m.r32(0x8B1470);
                eax = eax.wrapping_sub(self.m.r32(0x8B1470));
                self.m.w8(esp.wrapping_add(0xF), (1) as u8);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = esi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5198E8)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                edx = self.m.r32(0x8B1474);
                ebx = eax;
                pc = 0x5198F8;
                continue;
            }
            0x5198F4 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x5198F8;
                continue;
            }
            0x5198F8 => {
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x519924; continue; }
                pc = 0x5198FC;
                continue;
            }
            0x5198FC => {
                fl_a = ecx; fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519924; continue; }
                pc = 0x519900;
                continue;
            }
            0x519900 => {
                eax = 0x7FFFFFFF;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x519908)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = (((self.m.r8(esp.wrapping_add(0xF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x519917; continue; }
                pc = 0x519911;
                continue;
            }
            0x519911 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519917; continue; }
                pc = 0x519915;
                continue;
            }
            0x519915 => {
                ebx = eax;
                pc = 0x519917;
                continue;
            }
            0x519917 => {
                edx = self.m.r32(0x8B1474);
                self.m.w8(esp.wrapping_add(0xF), (1) as u8);
                pc = 0x51992B;
                continue;
            }
            0x519924 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0xF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x519947; continue; }
                pc = 0x51992B;
                continue;
            }
            0x51992B => {
                ecx = ebx;
                ebx = ebx.wrapping_mul(ebp);
                ecx = ecx.wrapping_mul(esi);
                let addo = self.m.r32(0x8B1470);
                ecx = ecx.wrapping_add(self.m.r32(0x8B1470));
                fl_a = ecx; fl_b = addo;
                let addo = edx;
                ebx = ebx.wrapping_add(edx);
                fl_a = ebx; fl_b = addo;
                self.m.w32(0x8B147C, (ecx));
                self.m.w32(0x8B1480, (ebx));
                pc = 0x519947;
                continue;
            }
            0x519947 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = eax;
                ecx = self.m.r32(edx.wrapping_add(0x7324));
                edx = self.m.r32(eax.wrapping_add(0x732C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1470; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 2;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51996F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541e50(&mut r) { self.gen_bt.push(0x51996F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5197D0, 0x51996F);
                fl_a = (((self.m.r8(esp.wrapping_add(0xF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x5199A3; continue; }
                pc = 0x519976;
                continue;
            }
            0x519976 => {
                ecx = self.m.r32(0x8B147C);
                edx = self.m.r32(edi.wrapping_add(0x2C));
                eax = 0x8000;
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x264));
                eax = eax.wrapping_sub(self.m.r32(edi.wrapping_add(0x264)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(0x8B1480);
                { let v = 0x44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edx.wrapping_add(0x524));
                { let v = 0x40000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5199A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x5199A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5197D0, 0x5199A3);
                pc = 0x5199A3;
                continue;
            }
            0x5199A3 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x5199b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5199b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5199B0, 0);
        let mut pc = 0x5199B0u32;
        loop {
            match pc {
            0x5199B0 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x510));
                let addo = 0x4310;
                eax = eax.wrapping_add(0x4310);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(0x98A4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5199DD; continue; }
                pc = 0x5199CA;
                continue;
            }
            0x5199CA => {
                fl_a = self.m.r32(ecx.wrapping_add(0x98AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5199DD; continue; }
                pc = 0x5199D3;
                continue;
            }
            0x5199D3 => {
                self.m.w32(ecx.wrapping_add(0x98A0), (1));
                pc = 0x5199DD;
                continue;
            }
            0x5199DD => {
                fl_a = self.m.r32(edi.wrapping_add(0x250)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5199FD; continue; }
                pc = 0x5199E6;
                continue;
            }
            0x5199E6 => {
                ecx = (((self.m.r8(eax.wrapping_add(0x38)) as u32) as u8 as i8 as i32) as u32);
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x254), (ecx));
                if (fl_a as i32) < 0 { pc = 0x5199FD; continue; }
                pc = 0x5199F4;
                continue;
            }
            0x5199F4 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi.wrapping_add(0x254), (ecx));
                pc = 0x5199FD;
                continue;
            }
            0x5199FD => {
                ecx = (self.m.r8(eax.wrapping_add(0x39)) as u32);
                ecx = ecx.wrapping_mul(0x15);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esp.wrapping_add(8));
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
                self.m.w32(edi.wrapping_add(0x260), (eax));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                self.m.w32(edi.wrapping_add(0x264), (ecx));
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                self.m.w32(edi.wrapping_add(0x25C), (0));
                self.m.w32(edi.wrapping_add(0x324), (0));
                self.m.w32(edi.wrapping_add(0x258), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519A52);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x519A52); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5199B0, 0x519A52);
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

    /// WA 0x519a60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_519a60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x519A60, 0);
        let mut pc = 0x519A60u32;
        loop {
            match pc {
            0x519A60 => {
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x258)); fl_b = edi;
                if fl_a == fl_b { pc = 0x519D31; continue; }
                pc = 0x519A7A;
                continue;
            }
            0x519A7A => {
                edx = self.m.r32(esi.wrapping_add(0x44));
                eax = self.m.r32(esi.wrapping_add(0x94));
                ecx = edx.wrapping_sub(0x65);
                fl_a = ecx; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x519ABD; continue; }
                pc = 0x519A8B;
                continue;
            }
            0x519A8B => {
                ecx = (self.m.r8(ecx.wrapping_add(0x519D4C)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x519D3C));
                continue;
            }
            0x519A99 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x519ABD; continue; }
                pc = 0x519AAB;
                continue;
            }
            0x519AAB => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x97;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519B0A; continue; }
                pc = 0x519ABD;
                continue;
            }
            0x519ABD => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = edi;
                if fl_a == fl_b { pc = 0x519D2B; continue; }
                pc = 0x519AC9;
                continue;
            }
            0x519AC9 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = edi;
                if fl_a != fl_b { pc = 0x519D2B; continue; }
                pc = 0x519AD5;
                continue;
            }
            0x519AD5 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x4D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519AF7; continue; }
                pc = 0x519AE4;
                continue;
            }
            0x519AE4 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x80000;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                eax = edx;
                pc = 0x519B02;
                continue;
            }
            0x519AF7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 0x89;
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                pc = 0x519B02;
                continue;
            }
            0x519B02 => {
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x519D2B; continue; }
                pc = 0x519B0A;
                continue;
            }
            0x519B0A => {
                let addo = 0x140000;
                { let v = (self.m.r32(esi.wrapping_add(0x324)).wrapping_add(0x140000)); self.m.w32(esi.wrapping_add(0x324), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x324)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x324));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x260));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esi.wrapping_add(0x25C), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519D2B; continue; }
                pc = 0x519B33;
                continue;
            }
            0x519B33 => {
                edi = self.m.r32(esi.wrapping_add(0x264));
                ebp = self.m.r32(esi.wrapping_add(0x88));
                ebx = self.m.r32(esi.wrapping_add(0x84));
                eax = edi;
                self.m.w32(esp.wrapping_add(0x1C), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519B50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575640(&mut r) { self.gen_bt.push(0x519B50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519B50);
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519B5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575670(&mut r) { self.gen_bt.push(0x519B5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519B5B);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x6B;
                edx = ebx;
                edi = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519B7E; continue; }
                pc = 0x519B72;
                continue;
            }
            0x519B72 => {
                edx = edx & 0xFFFF0000;
                fl_a = edx; fl_b = 0;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                pc = 0x519B7E;
                continue;
            }
            0x519B7E => {
                ebp = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                eax = self.m.r32(ecx);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x24));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519B99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519B99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519B99);
                ebp = eax;
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x519D31; continue; }
                pc = 0x519BA3;
                continue;
            }
            0x519BA3 => {
                edi = ebp;
                edi = edi.wrapping_mul(self.m.r32(esp.wrapping_add(0x10)));
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                ebx = ebp;
                ebx = ebx.wrapping_mul(self.m.r32(esp.wrapping_add(0x14)));
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                ebx = ebx.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = ebx; fl_b = addo;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x57; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esi.wrapping_add(0x258), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519BD6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x519BD6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519BD6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x519BE3; continue; }
                pc = 0x519BDA;
                continue;
            }
            0x519BDA => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519BE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546eb0(&mut r) { self.gen_bt.push(0x519BE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519BE3);
                pc = 0x519BE3;
                continue;
            }
            0x519BE3 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x23;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x519C20; continue; }
                pc = 0x519BF2;
                continue;
            }
            0x519BF2 => {
                fl_a = ebp; fl_b = 0xA;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x519D31; continue; }
                pc = 0x519BFB;
                continue;
            }
            0x519BFB => {
                edx = self.m.r32(esi.wrapping_add(0x264));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519C11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5008d0(&mut r) { self.gen_bt.push(0x519C11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519C11);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x519C30; continue; }
                pc = 0x519C15;
                continue;
            }
            0x519C15 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x519C20 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519C28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5009c0(&mut r) { self.gen_bt.push(0x519C28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519C28);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x519D31; continue; }
                pc = 0x519C30;
                continue;
            }
            0x519C30 => {
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x560);
                edi = 1;
                let addo = edi;
                { let v = (self.m.r32(eax).wrapping_add(edi)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x254));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x519C76; continue; }
                pc = 0x519C6D;
                continue;
            }
            0x519C6D => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x254), (eax));
                pc = 0x519C76;
                continue;
            }
            0x519C76 => {
                eax = self.m.r32(esi.wrapping_add(0x100));
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                eax = eax.wrapping_mul(0x9C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x51C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128), (ebx));
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x7B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519CA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519CA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519CA5);
                fl_a = self.m.r32(esi.wrapping_add(0x250)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x519D1A; continue; }
                pc = 0x519CAD;
                continue;
            }
            0x519CAD => {
                edx = self.m.r32(esi.wrapping_add(0x100));
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x284));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = self.m.r32(esi.wrapping_add(0x288));
                self.m.w32(esp.wrapping_add(0x2C), (edx));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x170));
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x294));
                self.m.w32(esp.wrapping_add(0x30), (eax));
                eax = self.m.r32(esi.wrapping_add(0x290));
                { let v = 0x49; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x40), (eax));
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                eax = esi;
                self.m.w32(esp.wrapping_add(0x4C), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519D15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_562ef0(&mut r) { self.gen_bt.push(0x519D15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519D15);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519D1A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x519D1A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519A60, 0x519D1A);
                pc = 0x519D1A;
                continue;
            }
            0x519D1A => {
                self.m.w32(esi.wrapping_add(0x250), (edi));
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x519D2B => {
                self.m.w32(esi.wrapping_add(0x258), (edi));
                pc = 0x519D31;
                continue;
            }
            0x519D31 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x519d80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_519d80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x519D80, 0);
        let mut pc = 0x519D80u32;
        loop {
            match pc {
            0x519D80 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD96C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x519DEB; continue; }
                pc = 0x519D8F;
                continue;
            }
            0x519D8F => {
                edx = self.m.r32(eax.wrapping_add(0x510));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x434A)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x519DB3; continue; }
                pc = 0x519D9F;
                continue;
            }
            0x519D9F => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x3333;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519DD9; continue; }
                pc = 0x519DAC;
                continue;
            }
            0x519DAC => {
                eax = 0x3333;
                pc = 0x519DE5;
                continue;
            }
            0x519DB3 => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                eax = self.m.r32(esi.wrapping_add(0x24C));
                if fl_a != fl_b { pc = 0x519DCB; continue; }
                pc = 0x519DBD;
                continue;
            }
            0x519DBD => {
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519DD9; continue; }
                pc = 0x519DC4;
                continue;
            }
            0x519DC4 => {
                eax = 0x8000;
                pc = 0x519DE5;
                continue;
            }
            0x519DCB => {
                fl_a = eax; fl_b = 0xC000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519DD9; continue; }
                pc = 0x519DD2;
                continue;
            }
            0x519DD2 => {
                eax = 0xC000;
                pc = 0x519DE5;
                continue;
            }
            0x519DD9 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x519DE5; continue; }
                pc = 0x519DE0;
                continue;
            }
            0x519DE0 => {
                eax = 0x10000;
                pc = 0x519DE5;
                continue;
            }
            0x519DE5 => {
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x519DEB;
                continue;
            }
            0x519DEB => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519DF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519DF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519D80, 0x519DF8);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(esi.wrapping_add(0x24C));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x18));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x21C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519E11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519E11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519D80, 0x519E11);
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x519E27; continue; }
                pc = 0x519E1A;
                continue;
            }
            0x519E1A => {
                eax = 0x20000;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x24C));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x24C)));
                pc = 0x519E2D;
                continue;
            }
            0x519E27 => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                pc = 0x519E2D;
                continue;
            }
            0x519E2D => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519E3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5199b0(&mut r) { self.gen_bt.push(0x519E3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519D80, 0x519E3A);
                self.m.w32(esi.wrapping_add(0x268), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x519e50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_519e50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x519E50, 0);
        let mut pc = 0x519E50u32;
        loop {
            match pc {
            0x519E50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519E62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519E62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519E50, 0x519E62);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x93; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519E74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519E74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519E50, 0x519E74);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x510));
                fl_a = (((self.m.r8(eax.wrapping_add(0x4348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if (fl_a as u8 as i8) <= (fl_b as u8 as i8) { pc = 0x519EFA; continue; }
                pc = 0x519E86;
                continue;
            }
            0x519E86 => {
                edi = self.m.r32(esi.wrapping_add(0x254));
                fl_a = edi & edi; fl_b = 0;
                ebx = 1;
                if fl_a != 0 { pc = 0x519E9C; continue; }
                pc = 0x519E95;
                continue;
            }
            0x519E95 => {
                { let v = 0x6B3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x519EE0;
                continue;
            }
            0x519E9C => {
                fl_a = edi; fl_b = 1;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x519EDB; continue; }
                pc = 0x519EA1;
                continue;
            }
            0x519EA1 => {
                eax = (eax & !0xFF) | (((self.m.r8(ecx.wrapping_add(0x7E27)) as u32)) & 0xFF);
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                fl_a = 0; fl_b = (((eax & 0xFF)) & 0xFF);
                eax = (eax & !0xFF) | ((0u32.wrapping_sub((eax & 0xFF))) & 0xFF);
                { let v = 0x6B5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519EBE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x519EBE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519E50, 0x519EBE);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519EC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5978a0(&mut r) { self.gen_bt.push(0x519EC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519E50, 0x519EC8);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E27)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                ebx = (ebx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                pc = 0x519EE9;
                continue;
            }
            0x519EDB => {
                { let v = 0x6B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x519EE0;
                continue;
            }
            0x519EE0 => {
                ecx = self.m.r32(ecx.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519EE9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53ea30(&mut r) { self.gen_bt.push(0x519EE9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519E50, 0x519EE9);
                pc = 0x519EE9;
                continue;
            }
            0x519EE9 => {
                ecx = self.m.r32(esi.wrapping_add(0x10C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x11;
                ecx = ecx.wrapping_add(0x11);
                fl_a = ecx; fl_b = addo;
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519EFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547fc0(&mut r) { self.gen_bt.push(0x519EFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519E50, 0x519EFA);
                pc = 0x519EFA;
                continue;
            }
            0x519EFA => {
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

    /// WA 0x519f00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_519f00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x519F00, 0);
        let mut pc = 0x519F00u32;
        loop {
            match pc {
            0x519F00 => {
                edx = self.m.r32(esi.wrapping_add(0x1A8));
                edx = edx.wrapping_mul(self.m.r32(esi.wrapping_add(0x8C)));
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x10));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0xBE00;
                edx = edx.wrapping_sub(0xBE00);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519F29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519F29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F00, 0x519F29);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x80), (0x3AE1));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x519F5C; continue; }
                pc = 0x519F3F;
                continue;
            }
            0x519F3F => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x519F51; continue; }
                pc = 0x519F48;
                continue;
            }
            0x519F48 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a == fl_b { pc = 0x519F5C; continue; }
                pc = 0x519F51;
                continue;
            }
            0x519F51 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x519F5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x519F5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F00, 0x519F5C);
                pc = 0x519F5C;
                continue;
            }
            0x519F5C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x519f60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_519f60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x519F60, 0);
        let mut pc = 0x519F60u32;
        loop {
            match pc {
            0x519F60 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x51A190; continue; }
                pc = 0x519F76;
                continue;
            }
            0x519F76 => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51A190; continue; }
                pc = 0x519F83;
                continue;
            }
            0x519F83 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51A190; continue; }
                pc = 0x519F90;
                continue;
            }
            0x519F90 => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x51A190; continue; }
                pc = 0x519FA0;
                continue;
            }
            0x519FA0 => {
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 7;
                if fl_a != fl_b { pc = 0x51A190; continue; }
                pc = 0x519FAA;
                continue;
            }
            0x519FAA => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A0F0; continue; }
                pc = 0x519FBD;
                continue;
            }
            0x519FBD => {
                ecx = self.m.r32(edi.wrapping_add(0x528));
                ebx = self.m.r32(ecx.wrapping_add(0x22C));
                eax = self.m.r32(esi.wrapping_add(0x94));
                ecx = 0x80000;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = ebx;
                ecx = ecx.wrapping_sub(ebx);
                pc = 0x519FD8;
                continue;
            }
            0x519FD8 => {
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x519FD8; continue; }
                pc = 0x519FE0;
                continue;
            }
            0x519FE0 => {
                eax = (self.m.r8(edi.wrapping_add(0x7E40)) as u32);
                ebp = self.m.r32(edi.wrapping_add(0x5E0));
                edi = self.m.r32(esi.wrapping_add(0x88));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                ebx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                ebx = ebx & 0x20;
                fl_a = ebx; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax & 0x10;
                fl_a = eax; fl_b = 0;
                ebx = ebx | eax;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                let addo = 0x60000;
                edi = edi.wrapping_add(0x60000);
                fl_a = edi; fl_b = addo;
                ebx = ebx | 0x20406;
                fl_a = ebx; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x14), (edx));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51A062; continue; }
                pc = 0x51A032;
                continue;
            }
            0x51A032 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(esi.wrapping_add(0xDC));
                eax = self.m.r32(edx.wrapping_add(0x528));
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A050);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x51A050); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A050);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51A066; continue; }
                pc = 0x51A054;
                continue;
            }
            0x51A054 => {
                let addo = 0x60000;
                edi = edi.wrapping_add(0x60000);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A032; continue; }
                pc = 0x51A05E;
                continue;
            }
            0x51A05E => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x51A062;
                continue;
            }
            0x51A062 => {
                edi = ebp;
                pc = 0x51A092;
                continue;
            }
            0x51A066 => {
                ebp = 5;
                pc = 0x51A070;
                continue;
            }
            0x51A070 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_a = edi; fl_b = 0x10000;
                edi = edi.wrapping_sub(0x10000);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebx;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A085);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516b10(&mut r) { self.gen_bt.push(0x51A085); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A085);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51A08E; continue; }
                pc = 0x51A089;
                continue;
            }
            0x51A089 => {
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x51A070; continue; }
                pc = 0x51A08E;
                continue;
            }
            0x51A08E => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x51A092;
                continue;
            }
            0x51A092 => {
                fl_a = edi; fl_b = self.m.r32(esp.wrapping_add(0x18));
                edi = edi.wrapping_sub(self.m.r32(esp.wrapping_add(0x18)));
                let addo = 0xFFFA0000;
                edx = edx.wrapping_add(0xFFFA0000);
                fl_a = edx; fl_b = addo;
                fl_a = edi; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A190; continue; }
                pc = 0x51A0A4;
                continue;
            }
            0x51A0A4 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x47;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A0C5; continue; }
                pc = 0x51A0B3;
                continue;
            }
            0x51A0B3 => {
                eax = edi;
                ecx = 0xE000;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x51A0D7;
                continue;
            }
            0x51A0C5 => {
                eax = edi.wrapping_mul(8);
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                pc = 0x51A0D7;
                continue;
            }
            0x51A0D7 => {
                fl_a = eax; fl_b = 0x320000;
                eax = eax.wrapping_sub(0x320000);
                self.m.w32(esi.wrapping_add(0x1E4), (eax));
                eax = esi;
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
                pc = 0x51A1A0;
                continue;
            }
            0x51A0F0 => {
                edi = self.m.r32(esi.wrapping_add(0x88));
                edx = self.m.r32(esi.wrapping_add(0x34));
                ebp = self.m.r32(esi.wrapping_add(0x84));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                let addo = 0x60000;
                edi = edi.wrapping_add(0x60000);
                fl_a = edi; fl_b = addo;
                pc = 0x51A10F;
                continue;
            }
            0x51A10F => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = edi;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51A13D; continue; }
                pc = 0x51A11F;
                continue;
            }
            0x51A11F => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A125);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51A125); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A125);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51A13D; continue; }
                pc = 0x51A129;
                continue;
            }
            0x51A129 => {
                let addo = 0x60000;
                ebx = ebx.wrapping_add(0x60000);
                fl_a = ebx; fl_b = addo;
                let addo = 0x60000;
                edi = edi.wrapping_add(0x60000);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = 0x1A40000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A10F; continue; }
                pc = 0x51A13D;
                continue;
            }
            0x51A13D => {
                edi = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x34), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A14E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51A14E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A14E);
                eax = self.m.r32(esi.wrapping_add(0x3C4));
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = eax; fl_b = 6;
                eax = eax.wrapping_sub(6);
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = ebx; fl_b = eax;
                self.m.w32(esi.wrapping_add(0x34), (edx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A190; continue; }
                pc = 0x51A165;
                continue;
            }
            0x51A165 => {
                eax = ebx.wrapping_mul(8);
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x320000;
                eax = eax.wrapping_sub(0x320000);
                self.m.w32(esi.wrapping_add(0x1E4), (eax));
                eax = esi;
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
                pc = 0x51A1A0;
                continue;
            }
            0x51A190 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51A1A0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                ebx = self.m.r32(esi.wrapping_add(0x34));
                edx = 1;
                self.m.w32(esi.wrapping_add(0x290), (edx));
                self.m.w32(esi.wrapping_add(0x294), (edx));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x72;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A1E7; continue; }
                pc = 0x51A1E0;
                continue;
            }
            0x51A1E0 => {
                self.m.w32(esi.wrapping_add(0x34), (2));
                pc = 0x51A1E7;
                continue;
            }
            0x51A1E7 => {
                edi = ecx.wrapping_add(0xC0000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A1F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51A1F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A1F3);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x34), (ebx));
                if fl_a == 0 { pc = 0x51A39F; continue; }
                pc = 0x51A1FE;
                continue;
            }
            0x51A1FE => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51A2D7; continue; }
                pc = 0x51A211;
                continue;
            }
            0x51A211 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A216);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x51A216); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A216);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A22E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A22E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A22E);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A23F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x51A23F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A23F);
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                edi = self.m.r32(ecx);
                { let v = 0x6FD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A251);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x51A251); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A251);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                ebp = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664518; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x51A279; continue; }
                pc = 0x51A26D;
                continue;
            }
            0x51A26D => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A274);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A274); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A274);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                pc = 0x51A2D7;
                continue;
            }
            0x51A279 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A28A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x51A28A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A28A);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51A2A6; continue; }
                pc = 0x51A296;
                continue;
            }
            0x51A296 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A29C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A29C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A29C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A2A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x51A2A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A2A1);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x51A2A6;
                continue;
            }
            0x51A2A6 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x51A2C8; continue; }
                pc = 0x51A2B4;
                continue;
            }
            0x51A2B4 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51A2B4; continue; }
                pc = 0x51A2C8;
                continue;
            }
            0x51A2C8 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A2D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A2D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A2D4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51A2D7;
                continue;
            }
            0x51A2D7 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                { let v = 0x8000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xC0000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A2EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5008d0(&mut r) { self.gen_bt.push(0x51A2EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A2EF);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A2FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A2FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A2FA);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0xA8;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A335; continue; }
                pc = 0x51A30C;
                continue;
            }
            0x51A30C => {
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A324; continue; }
                pc = 0x51A31E;
                continue;
            }
            0x51A31E => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x51A324;
                continue;
            }
            0x51A324 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51A335; continue; }
                pc = 0x51A32F;
                continue;
            }
            0x51A32F => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x51A335;
                continue;
            }
            0x51A335 => {
                edx = self.m.r32(esi.wrapping_add(0xFC));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xF0);
                ecx = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7708));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A35C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51A35C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A35C);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x28);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x30);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A37F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cb60(&mut r) { self.gen_bt.push(0x51A37F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A37F);
                edx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A39A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c3d0(&mut r) { self.gen_bt.push(0x51A39A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A39A);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A39F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x51A39F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x519F60, 0x51A39F);
                pc = 0x51A39F;
                continue;
            }
            0x51A39F => {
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

    /// WA 0x51a3b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51a3b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51A3B0, 0);
        let mut pc = 0x51A3B0u32;
        loop {
            match pc {
            0x51A3B0 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A3BE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A3BE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A3B0, 0x51A3BE);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x1C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 8;
                ebx = (ebx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = ebx; fl_b = 1;
                ebx = ebx.wrapping_sub(1);
                ebx = ebx & 0x1000000;
                fl_a = ebx; fl_b = 0;
                ebx = ebx ^ 0x92;
                fl_a = ebx; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A3ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A3ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A3B0, 0x51A3ED);
                self.m.w32(esi.wrapping_add(0x80), (0x75C2));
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

    /// WA 0x51a400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51a400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51A400, 0);
        let mut pc = 0x51A400u32;
        loop {
            match pc {
            0x51A400 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 8;
                eax = self.m.r32(esi.wrapping_add(0x8C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51A452; continue; }
                pc = 0x51A416;
                continue;
            }
            0x51A416 => {
                let addo = 0xFFFF8000;
                eax = eax.wrapping_add(0xFFFF8000);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x6000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51A42E; continue; }
                pc = 0x51A427;
                continue;
            }
            0x51A427 => {
                eax = 0x6000;
                pc = 0x51A43A;
                continue;
            }
            0x51A42E => {
                fl_a = eax; fl_b = 0xA000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51A43A; continue; }
                pc = 0x51A435;
                continue;
            }
            0x51A435 => {
                eax = 0xA000;
                pc = 0x51A43A;
                continue;
            }
            0x51A43A => {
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
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51A468;
                continue;
            }
            0x51A452 => {
                edi = self.m.r32(esi.wrapping_add(0x1A8));
                edi = edi.wrapping_mul(eax);
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                let addo = 0x8600;
                edi = edi.wrapping_add(0x8600);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51A468;
                continue;
            }
            0x51A468 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x10));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A475);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A475); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A400, 0x51A475);
                edi = self.m.r32(esi.wrapping_add(0xC8));
                ecx = self.m.r32(esi.wrapping_add(0x1E4));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                eax = 0x1B4E81B5;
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
                let addo = ecx;
                { let v = (self.m.r32(esi.wrapping_add(0x1E8)).wrapping_add(ecx)); self.m.w32(esi.wrapping_add(0x1E8), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1E8)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x1E8));
                fl_a = eax; fl_b = 0xFFFC0000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51A4AE; continue; }
                pc = 0x51A4A7;
                continue;
            }
            0x51A4A7 => {
                eax = 0xFFFC0000;
                pc = 0x51A4BA;
                continue;
            }
            0x51A4AE => {
                fl_a = eax; fl_b = 0x40000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51A4BA; continue; }
                pc = 0x51A4B5;
                continue;
            }
            0x51A4B5 => {
                eax = 0x40000;
                pc = 0x51A4BA;
                continue;
            }
            0x51A4BA => {
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x1E8), (eax));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A4CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500d00(&mut r) { self.gen_bt.push(0x51A4CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A400, 0x51A4CA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51A4F5; continue; }
                pc = 0x51A4CE;
                continue;
            }
            0x51A4CE => {
                eax = self.m.r32(esi.wrapping_add(0x1E8));
                ecx = eax.wrapping_mul(4);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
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
                self.m.w32(esi.wrapping_add(0x1E8), (eax));
                pc = 0x51A4F5;
                continue;
            }
            0x51A4F5 => {
                eax = self.m.r32(esi.wrapping_add(0x1E8));
                ecx = 0xFEB8;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x1E8), (eax));
                fl_a = (((self.m.r8(edx.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51A538; continue; }
                pc = 0x51A51B;
                continue;
            }
            0x51A51B => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51A52D; continue; }
                pc = 0x51A524;
                continue;
            }
            0x51A524 => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51A538; continue; }
                pc = 0x51A52D;
                continue;
            }
            0x51A52D => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A538);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A538); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A400, 0x51A538);
                pc = 0x51A538;
                continue;
            }
            0x51A538 => {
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

    /// WA 0x51a540 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51a540(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51A540, 0);
        let mut pc = 0x51A540u32;
        loop {
            match pc {
            0x51A540 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x51A66D; continue; }
                pc = 0x51A550;
                continue;
            }
            0x51A550 => {
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51A66D; continue; }
                pc = 0x51A55D;
                continue;
            }
            0x51A55D => {
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51A66D; continue; }
                pc = 0x51A56A;
                continue;
            }
            0x51A56A => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x51A66D; continue; }
                pc = 0x51A57A;
                continue;
            }
            0x51A57A => {
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0xC;
                if fl_a != fl_b { pc = 0x51A66D; continue; }
                pc = 0x51A584;
                continue;
            }
            0x51A584 => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xEF38)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51A666; continue; }
                pc = 0x51A597;
                continue;
            }
            0x51A597 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A59C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f100(&mut r) { self.gen_bt.push(0x51A59C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A59C);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xEF38));
                { let v = 0x664488; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A5B4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A5B4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A5B4);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                edi = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A5C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f190(&mut r) { self.gen_bt.push(0x51A5C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A5C5);
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                edi = self.m.r32(ecx);
                { let v = 0x6FD; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A5D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x51A5D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A5D7);
                fl_a = (((self.m.r8(0x6B39C2) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                ebp = self.m.r32(ecx.wrapping_add(0xEF38));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x664518; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x51A608; continue; }
                pc = 0x51A5F3;
                continue;
            }
            0x51A5F3 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x64946C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A5FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A5FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A5FA);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A604);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a680(&mut r) { self.gen_bt.push(0x51A604); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A604);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51A608 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3FFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A619);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d12f1(&mut r) { self.gen_bt.push(0x51A619); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A619);
                eax = self.m.r32(0x7A0ED8);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51A635; continue; }
                pc = 0x51A625;
                continue;
            }
            0x51A625 => {
                let tgt = self.m.r32(0x61A2EC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A62B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A62B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A62B);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A630);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_592280(&mut r) { self.gen_bt.push(0x51A630); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A630);
                self.m.w32(0x7A0ED8, (eax));
                pc = 0x51A635;
                continue;
            }
            0x51A635 => {
                fl_a = (((self.m.r8(0x779428) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                ecx = 0x779428;
                if fl_a == fl_b { pc = 0x51A657; continue; }
                pc = 0x51A643;
                continue;
            }
            0x51A643 => {
                edx = (self.m.r8(ecx) as u32);
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x100)) as u32)) & 0xFF);
                self.m.w8(ecx, ((edx & 0xFF)) as u8);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = (((self.m.r8(ecx) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51A643; continue; }
                pc = 0x51A657;
                continue;
            }
            0x51A657 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x779428; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x649468);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A663);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A663); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A663);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                pc = 0x51A666;
                continue;
            }
            0x51A666 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A66D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a680(&mut r) { self.gen_bt.push(0x51A66D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A540, 0x51A66D);
                pc = 0x51A66D;
                continue;
            }
            0x51A66D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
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

    /// WA 0x51a680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51a680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51A680, 0);
        let mut pc = 0x51A680u32;
        loop {
            match pc {
            0x51A680 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x7D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(esi.wrapping_add(0x268), (0));
                self.m.w32(esi.wrapping_add(0x248), (0));
                self.m.w32(esi.wrapping_add(0x290), (1));
                self.m.w32(esi.wrapping_add(0x294), (1));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A6B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A6B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A680, 0x51A6B9);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A6DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cb60(&mut r) { self.gen_bt.push(0x51A6DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A680, 0x51A6DC);
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A6F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c3d0(&mut r) { self.gen_bt.push(0x51A6F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A680, 0x51A6F7);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A6FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x51A6FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A680, 0x51A6FC);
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

    /// WA 0x51a710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51a710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51A710, 0);
        let mut pc = 0x51A710u32;
        loop {
            match pc {
            0x51A710 => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A71D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A71D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A710, 0x51A71D);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x11F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A72F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A72F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A710, 0x51A72F);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x120; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A741);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A741); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A710, 0x51A741);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51a750 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51a750(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51A750, 0);
        let mut pc = 0x51A750u32;
        loop {
            match pc {
            0x51A750 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A76C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51A76C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A750, 0x51A76C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51A786; continue; }
                pc = 0x51A770;
                continue;
            }
            0x51A770 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A786);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A786); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A750, 0x51A786);
                pc = 0x51A786;
                continue;
            }
            0x51A786 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x5E0));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A79E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x51A79E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A750, 0x51A79E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A7A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51eb00(&mut r) { self.gen_bt.push(0x51A7A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A750, 0x51A7A3);
                esi = self.m.r32(esp);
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

    /// WA 0x51a7b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51a7b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51A7B0, 0);
        let mut pc = 0x51A7B0u32;
        loop {
            match pc {
            0x51A7B0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 3;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590)).wrapping_add(3)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590)); fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x590);
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0x9C);
                let addo = 0x4628;
                edx = edx.wrapping_add(0x4628);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = 5;
                { let v = (self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594)).wrapping_add(5)); self.m.w32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594), v); }
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594)); fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x594);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x28);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A838);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cb60(&mut r) { self.gen_bt.push(0x51A838); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A7B0, 0x51A838);
                ebx = self.m.r32(esi.wrapping_add(0x84));
                edi = self.m.r32(esi.wrapping_add(0x88));
                ebx = ebx & 0xFFFF0000;
                fl_a = ebx; fl_b = 0;
                edi = edi & 0xFFFF0000;
                fl_a = edi; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A856);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51A856); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A7B0, 0x51A856);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                self.m.w32(esi.wrapping_add(0x1F4), (ebx));
                self.m.w32(esi.wrapping_add(0x1EC), (0));
                self.m.w32(esi.wrapping_add(0x1F0), (0));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A87D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A87D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A7B0, 0x51A87D);
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0x8C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A88F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A88F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A7B0, 0x51A88F);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                self.m.w32(esi.wrapping_add(0x268), (0));
                ecx = self.m.r32(eax.wrapping_add(0x44));
                ecx = ecx.wrapping_mul(0x3E8);
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x27C), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x24));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0xD9;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esi.wrapping_add(0x48), (ecx));
                esi = self.m.r32(esp);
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

    /// WA 0x51a8f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51a8f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51A8F0, 0);
        let mut pc = 0x51A8F0u32;
        loop {
            match pc {
            0x51A8F0 => {
                fl_a = esp; fl_b = 0x2C;
                esp = esp.wrapping_sub(0x2C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x38);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x28);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A910);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A910); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51A910);
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0x8C;
                if fl_a != fl_b { pc = 0x51AC3C; continue; }
                pc = 0x51A91E;
                continue;
            }
            0x51A91E => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x3C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x2C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x40);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A93A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51cb60(&mut r) { self.gen_bt.push(0x51A93A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51A93A);
                let addo = 0xF5C;
                { let v = (self.m.r32(esi.wrapping_add(0x1F0)).wrapping_add(0xF5C)); self.m.w32(esi.wrapping_add(0x1F0), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x1F0)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x1F0));
                ecx = self.m.r32(esi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                ebx = self.m.r32(esi.wrapping_add(0x84));
                edi = self.m.r32(esi.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                self.m.w32(esp.wrapping_add(0x34), (ebx));
                self.m.w32(esp.wrapping_add(0x38), (edi));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51A96C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51A96C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51A96C);
                eax = self.m.r32(esi.wrapping_add(0x1F0));
                ecx = eax;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x1EC));
                if fl_a == fl_b { pc = 0x51A98B; continue; }
                pc = 0x51A97F;
                continue;
            }
            0x51A97F => {
                self.m.w32(esi.wrapping_add(0x1F4), (ebx));
                self.m.w32(esi.wrapping_add(0x1EC), (ecx));
                pc = 0x51A98B;
                continue;
            }
            0x51A98B => {
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x1A8));
                eax = eax.wrapping_mul(ecx);
                ebp = eax.wrapping_add(eax.wrapping_mul(8));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = 0x90000;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = 0xF5C;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = edx;
                eax = (eax >> 16) | (ebx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edx = eax;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                let addo = eax;
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(eax.wrapping_add(0x40));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (edi));
                edi = eax;
                let addo = self.m.r32(esi.wrapping_add(0x1F4));
                ebp = ebp.wrapping_add(self.m.r32(esi.wrapping_add(0x1F4)));
                fl_a = ebp; fl_b = addo;
                eax = 0xB60B60B7;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edi = eax;
                edx = eax;
                ebx = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                ebx = ebx & 0x3F;
                fl_a = ebx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_c = ((ebx as u64) >> (32 - 10)) as u32 & 1;
                ebx = ebx.wrapping_shl(0xA & 31);
                fl_a = ebx; fl_b = 0;
                fl_c = (((edx as i32) >> (6 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (6 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edi = edi & 0x3F;
                fl_a = edi; fl_b = 0;
                edx = edx & 0x3FF;
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                ebx = (ebx & !0xFF) | (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                let addo = 0x100;
                edx = edx.wrapping_add(0x100);
                fl_a = edx; fl_b = addo;
                fl_c = ((edi as u64) >> (32 - 10)) as u32 & 1;
                edi = edi.wrapping_shl(0xA & 31);
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax & 0x20;
                fl_a = eax; fl_b = 0;
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                ebx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                ebx = ebx & 0x10;
                fl_a = ebx; fl_b = 0;
                eax = eax | ebx;
                fl_a = eax; fl_b = 0;
                ebx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = eax | 0x21C4C;
                fl_a = eax; fl_b = 0;
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                edi = edx;
                eax = (eax >> 16) | (edi.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x37; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 7; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                edx = eax;
                edi = self.m.r32(esi.wrapping_add(0x36C));
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                ebx = self.m.r32(edi.wrapping_add(0x3C));
                edx = edx.wrapping_mul(ebx);
                eax = 0x99999999;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                edx = self.m.r32(esp.wrapping_add(0x2C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x34));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x34)));
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x44)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x44), (edx));
                edx = eax;
                let addo = self.m.r32(esp.wrapping_add(0x34));
                edx = edx.wrapping_add(self.m.r32(esp.wrapping_add(0x34)));
                fl_a = edx; fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x44));
                edx = edx.wrapping_mul(ebx);
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebx = self.m.r32(esp.wrapping_add(0x38));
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
                edx = self.m.r32(edi.wrapping_add(0x38));
                eax = eax.wrapping_mul(ecx);
                ecx = ecx.wrapping_mul(0xC0000);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x190000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xC0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AB13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5193d0(&mut r) { self.gen_bt.push(0x51AB13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51AB13);
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                eax = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51AB3F; continue; }
                pc = 0x51AB20;
                continue;
            }
            0x51AB20 => {
                fl_a = eax; fl_b = 0xFFFFE667;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51AB2E; continue; }
                pc = 0x51AB27;
                continue;
            }
            0x51AB27 => {
                eax = 6;
                pc = 0x51AB5C;
                continue;
            }
            0x51AB2E => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x1999;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                let addo = 7;
                ecx = ecx.wrapping_add(7);
                fl_a = ecx; fl_b = addo;
                eax = ecx;
                pc = 0x51AB5C;
                continue;
            }
            0x51AB3F => {
                fl_a = eax; fl_b = 0xFFFFE667;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51AB4D; continue; }
                pc = 0x51AB46;
                continue;
            }
            0x51AB46 => {
                eax = 9;
                pc = 0x51AB5C;
                continue;
            }
            0x51AB4D => {
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x1999;
                edx = (edx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                let addo = 0xA;
                edx = edx.wrapping_add(0xA);
                fl_a = edx; fl_b = addo;
                eax = edx;
                pc = 0x51AB5C;
                continue;
            }
            0x51AB5C => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edi = ebx;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0xC));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AB76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51AB76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51AB76);
                ecx = self.m.r32(esi.wrapping_add(0x34));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esi.wrapping_add(0x34), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AB8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51AB8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51AB8C);
                fl_a = eax & eax; fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(esi.wrapping_add(0x34), (edx));
                if fl_a != 0 { pc = 0x51ABAA; continue; }
                pc = 0x51AB97;
                continue;
            }
            0x51AB97 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ABA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51ABA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51ABA2);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51ABAA => {
                edi = ebx.wrapping_add(0x60000);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ABB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51ABB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51ABB6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51ABDB; continue; }
                pc = 0x51ABBA;
                continue;
            }
            0x51ABBA => {
                eax = self.m.r32(esp.wrapping_add(0x30));
                edi = self.m.r32(esp.wrapping_add(0x34));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ABC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51ABC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51ABC8);
                pc = 0x51ABC8;
                continue;
            }
            0x51ABC8 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ABD3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51ABD3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51ABD3);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51ABDB => {
                edi = ebx.wrapping_add(0x50000);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ABE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51ABE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51ABE7);
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x51ABF4; continue; }
                pc = 0x51ABEC;
                continue;
            }
            0x51ABEC => {
                edi = ebx.wrapping_add(0x30000);
                pc = 0x51AC22;
                continue;
            }
            0x51ABF4 => {
                edi = ebx.wrapping_add(0x40000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ABFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51ABFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51ABFF);
                fl_a = eax & eax; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x51AC0C; continue; }
                pc = 0x51AC04;
                continue;
            }
            0x51AC04 => {
                edi = ebx.wrapping_add(0x20000);
                pc = 0x51AC22;
                continue;
            }
            0x51AC0C => {
                edi = ebx.wrapping_add(0x30000);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AC17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51AC17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51AC17);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51AC27; continue; }
                pc = 0x51AC1B;
                continue;
            }
            0x51AC1B => {
                edi = ebx.wrapping_add(0x10000);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51AC22;
                continue;
            }
            0x51AC22 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AC27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x51AC27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51AC27);
                pc = 0x51AC27;
                continue;
            }
            0x51AC27 => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(esi.wrapping_add(0x27C)).wrapping_add(0xFFFFFFEC)); self.m.w32(esi.wrapping_add(0x27C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x27C)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x27C)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51ABC8; continue; }
                pc = 0x51AC37;
                continue;
            }
            0x51AC37 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AC3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x51AC3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51A8F0, 0x51AC3C);
                pc = 0x51AC3C;
                continue;
            }
            0x51AC3C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x2C;
                esp = esp.wrapping_add(0x2C);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51ac50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ac50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51AC50, 0);
        let mut pc = 0x51AC50u32;
        loop {
            match pc {
            0x51AC50 => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x88));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x84));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(0x60000);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x48), (0));
                eax = self.m.r32(eax.wrapping_add(0x528));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AC88);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x51AC88); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AC50, 0x51AC88);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51AD09; continue; }
                pc = 0x51AC8C;
                continue;
            }
            0x51AC8C => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x528));
                ecx = self.m.r32(esi.wrapping_add(0x34));
                edx = self.m.r32(esi.wrapping_add(0xDC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x10000;
                ebx = ebx.wrapping_add(0x10000);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ACAF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x51ACAF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AC50, 0x51ACAF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51ACCF; continue; }
                pc = 0x51ACB3;
                continue;
            }
            0x51ACB3 => {
                fl_a = self.m.r32(esi.wrapping_add(0xAC)); fl_b = eax;
                self.m.w32(esi.wrapping_add(0x84), (edi));
                self.m.w32(esi.wrapping_add(0x88), (ebx));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51AC8C; continue; }
                pc = 0x51ACC7;
                continue;
            }
            0x51ACC7 => {
                self.m.w32(esi.wrapping_add(0xAC), (eax));
                pc = 0x51AC8C;
                continue;
            }
            0x51ACCF => {
                ecx = self.m.r32(esi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ACDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51ACDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AC50, 0x51ACDC);
                eax = self.m.r32(esi.wrapping_add(0x24C));
                edi = self.m.r32(esi.wrapping_add(0x368));
                ebx = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x36C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ACF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c060(&mut r) { self.gen_bt.push(0x51ACF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AC50, 0x51ACF7);
                edx = self.m.r32(ebx.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51ACFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51ACFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AC50, 0x51ACFF);
                self.m.w32(esi.wrapping_add(0x19C), (1));
                pc = 0x51AD09;
                continue;
            }
            0x51AD09 => {
                edi = self.m.r32(esp);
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

    /// WA 0x51ad10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ad10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51AD10, 0);
        let mut pc = 0x51AD10u32;
        loop {
            match pc {
            0x51AD10 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ecx = self.m.r32(edi.wrapping_add(0x368));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                edx = esp.wrapping_add(4);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0xC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AD2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51AD2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AD10, 0x51AD2D);
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = 0x190;
                eax = eax.wrapping_sub(0x190);
                if fl_a == fl_b { pc = 0x51AE12; continue; }
                pc = 0x51AD3C;
                continue;
            }
            0x51AD3C => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x51AD64; continue; }
                pc = 0x51AD41;
                continue;
            }
            0x51AD41 => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a != fl_b { pc = 0x51AD54; continue; }
                pc = 0x51AD46;
                continue;
            }
            0x51AD46 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51AE47; continue; }
                pc = 0x51AD54;
                continue;
            }
            0x51AD54 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AD5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51AD5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AD10, 0x51AD5F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51AD64 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51AD93; continue; }
                pc = 0x51AD6F;
                continue;
            }
            0x51AD6F => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AD7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51AD7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AD10, 0x51AD7C);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x196; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AD8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51AD8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AD10, 0x51AD8E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51AD93 => {
                fl_a = eax; fl_b = 0x4000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51AE47; continue; }
                pc = 0x51AD9E;
                continue;
            }
            0x51AD9E => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = (self.m.r8(ecx.wrapping_add(0x7E40)) as u32);
                ecx = self.m.r32(edi.wrapping_add(0x36C));
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((3) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x20;
                fl_a = edx; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = eax & 0x10;
                fl_a = eax; fl_b = 0;
                edx = edx | eax;
                fl_a = edx; fl_b = 0;
                eax = self.m.r32(edi.wrapping_add(0x88));
                edx = edx | 0x21844;
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = (self.m.r8(ecx.wrapping_add(0x38)) as u32);
                ecx = self.m.r32(edi.wrapping_add(0x1A8));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_mul(0x140000);
                let addo = self.m.r32(edi.wrapping_add(0x84));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(0x84)));
                fl_a = ecx; fl_b = addo;
                { let v = 0x21; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0xA0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1C0000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AE0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5193d0(&mut r) { self.gen_bt.push(0x51AE0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AD10, 0x51AE0D);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 8;
                esp = esp.wrapping_add(8);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51AE12 => {
                fl_a = self.m.r32(esp.wrapping_add(4)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51AE47; continue; }
                pc = 0x51AE1C;
                continue;
            }
            0x51AE1C => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AE29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51AE29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AD10, 0x51AE29);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x193; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AE3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51AE3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AD10, 0x51AE3B);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x22; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AE47);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x51AE47); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AD10, 0x51AE47);
                pc = 0x51AE47;
                continue;
            }
            0x51AE47 => {
                edi = self.m.r32(esp);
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

    /// WA 0x51ae50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51ae50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51AE50, 0);
        let mut pc = 0x51AE50u32;
        loop {
            match pc {
            0x51AE50 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                fl_a = self.m.r32(edi.wrapping_add(0x258)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x51AE8A; continue; }
                pc = 0x51AE63;
                continue;
            }
            0x51AE63 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                eax = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x1A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51B0A1; continue; }
                pc = 0x51AE78;
                continue;
            }
            0x51AE78 => {
                fl_a = eax; fl_b = 0x1C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51AE8A; continue; }
                pc = 0x51AE7D;
                continue;
            }
            0x51AE7D => {
                fl_a = self.m.r32(edi.wrapping_add(0x250)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B0A1; continue; }
                pc = 0x51AE8A;
                continue;
            }
            0x51AE8A => {
                eax = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x100));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0x9C);
                esi = eax;
                esi = esi.wrapping_mul(0x51C);
                let addo = ecx;
                edx = edx.wrapping_add(ecx);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51B0A1; continue; }
                pc = 0x51AEB7;
                continue;
            }
            0x51AEB7 => {
                fl_a = self.m.r32(edi.wrapping_add(0x284)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51B0A1; continue; }
                pc = 0x51AEC4;
                continue;
            }
            0x51AEC4 => {
                fl_a = self.m.r32(edi.wrapping_add(0x108)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51B0A1; continue; }
                pc = 0x51AED1;
                continue;
            }
            0x51AED1 => {
                esi = ecx.wrapping_add(0x4628);
                edx = ebp;
                self.m.w32(edi.wrapping_add(0x170), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AEE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225e0(&mut r) { self.gen_bt.push(0x51AEE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AE50, 0x51AEE4);
                ebp = ebp.wrapping_mul(0x1D0);
                ebx = eax;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi.wrapping_add(0x174), (ebx));
                let addo = self.m.r32(eax.wrapping_add(0x510));
                ebp = ebp.wrapping_add(self.m.r32(eax.wrapping_add(0x510)));
                fl_a = ebp; fl_b = addo;
                eax = esp.wrapping_add(0x30);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x1C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x2C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x36C), (ebp));
                esi = self.m.r32(edi.wrapping_add(0x36C));
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x40);
                edx = esp.wrapping_add(0x44);
                self.m.w32(edi.wrapping_add(0x268), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51AF3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565c10(&mut r) { self.gen_bt.push(0x51AF3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AE50, 0x51AF3B);
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x51AF53; continue; }
                pc = 0x51AF41;
                continue;
            }
            0x51AF41 => {
                fl_a = ebx; fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51AF53; continue; }
                pc = 0x51AF45;
                continue;
            }
            0x51AF45 => {
                fl_a = self.m.r32(edi.wrapping_add(0x2C4)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51AF53; continue; }
                pc = 0x51AF4D;
                continue;
            }
            0x51AF4D => {
                self.m.w32(edi.wrapping_add(0x2C4), (ebx));
                pc = 0x51AF53;
                continue;
            }
            0x51AF53 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                self.m.w32(edi.wrapping_add(0x288), (eax));
                eax = self.m.r32(esi.wrapping_add(0x30));
                fl_a = eax; fl_b = 4;
                if fl_a > fl_b { pc = 0x51AFF4; continue; }
                pc = 0x51AF68;
                continue;
            }
            0x51AF68 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51B0AC));
                continue;
            }
            0x51AF6F => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD96F)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51AFF4; continue; }
                pc = 0x51AF7E;
                continue;
            }
            0x51AF7E => {
                fl_a = self.m.r32(esi.wrapping_add(0x34)); fl_b = 0xA;
                if fl_a != fl_b { pc = 0x51AFF4; continue; }
                pc = 0x51AF84;
                continue;
            }
            0x51AF84 => {
                eax = self.m.r32(edi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x4000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51AF98; continue; }
                pc = 0x51AF91;
                continue;
            }
            0x51AF91 => {
                eax = 0x4000;
                pc = 0x51AFEE;
                continue;
            }
            0x51AF98 => {
                fl_a = eax; fl_b = 0xC000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51AFEE; continue; }
                pc = 0x51AF9F;
                continue;
            }
            0x51AF9F => {
                eax = 0xC000;
                pc = 0x51AFEE;
                continue;
            }
            0x51AFA6 => {
                esi = self.m.r32(esi.wrapping_add(0x34));
                eax = esi.wrapping_sub(1);
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51AFF4; continue; }
                pc = 0x51AFB1;
                continue;
            }
            0x51AFB1 => {
                edx = (self.m.r8(eax.wrapping_add(0x51B0C8)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51B0C0));
                continue;
            }
            0x51AFBF => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD96F)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51AFF4; continue; }
                pc = 0x51AFCE;
                continue;
            }
            0x51AFCE => {
                eax = self.m.r32(edi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51AFE2; continue; }
                pc = 0x51AFDB;
                continue;
            }
            0x51AFDB => {
                eax = 0x8000;
                pc = 0x51AFEE;
                continue;
            }
            0x51AFE2 => {
                fl_a = eax; fl_b = 0xD999;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51AFEE; continue; }
                pc = 0x51AFE9;
                continue;
            }
            0x51AFE9 => {
                eax = 0xD999;
                pc = 0x51AFEE;
                continue;
            }
            0x51AFEE => {
                self.m.w32(edi.wrapping_add(0x24C), (eax));
                pc = 0x51AFF4;
                continue;
            }
            0x51AFF4 => {
                fl_a = self.m.r32(edi.wrapping_add(0x104)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x51B0A1; continue; }
                pc = 0x51B000;
                continue;
            }
            0x51B000 => {
                fl_a = self.m.r32(edi.wrapping_add(0x28C)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x51B0A1; continue; }
                pc = 0x51B00C;
                continue;
            }
            0x51B00C => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x51B0A1; continue; }
                pc = 0x51B016;
                continue;
            }
            0x51B016 => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B01D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_510600(&mut r) { self.gen_bt.push(0x51B01D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AE50, 0x51B01D);
                eax = self.m.r32(edi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x51B031; continue; }
                pc = 0x51B025;
                continue;
            }
            0x51B025 => {
                fl_a = eax; fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x51B031; continue; }
                pc = 0x51B02C;
                continue;
            }
            0x51B02C => {
                fl_a = eax; fl_b = 0x67;
                if fl_a != fl_b { pc = 0x51B0A1; continue; }
                pc = 0x51B031;
                continue;
            }
            0x51B031 => {
                fl_a = eax; fl_b = 0x67;
                if fl_a != fl_b { pc = 0x51B041; continue; }
                pc = 0x51B036;
                continue;
            }
            0x51B036 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B041);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51B041); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AE50, 0x51B041);
                pc = 0x51B041;
                continue;
            }
            0x51B041 => {
                eax = self.m.r32(edi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                fl_a = ecx; fl_b = 4;
                if fl_a > fl_b { pc = 0x51B07A; continue; }
                pc = 0x51B04F;
                continue;
            }
            0x51B04F => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51B0E0));
                continue;
            }
            0x51B056 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51B07A; continue; }
                pc = 0x51B061;
                continue;
            }
            0x51B061 => {
                ecx = (self.m.r8(eax.wrapping_add(0x51B0FC)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51B0F4));
                continue;
            }
            0x51B06F => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B07A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51B07A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AE50, 0x51B07A);
                pc = 0x51B07A;
                continue;
            }
            0x51B07A => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B081);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x51B081); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AE50, 0x51B081);
                ecx = self.m.r32(edi.wrapping_add(0x158));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B095);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x51B095); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51AE50, 0x51B095);
                self.m.w32(edi.wrapping_add(0x37C), (ebp));
                self.m.w32(edi.wrapping_add(0x384), (ebp));
                pc = 0x51B0A1;
                continue;
            }
            0x51B0A1 => {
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

    /// WA 0x51b120 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51b120(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51B120, 0);
        let mut pc = 0x51B120u32;
        loop {
            match pc {
            0x51B120 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B283; continue; }
                pc = 0x51B12E;
                continue;
            }
            0x51B12E => {
                fl_a = self.m.r32(esi.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B283; continue; }
                pc = 0x51B13B;
                continue;
            }
            0x51B13B => {
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(ecx.wrapping_add(0x30));
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x51B273; continue; }
                pc = 0x51B14D;
                continue;
            }
            0x51B14D => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x51B283; continue; }
                pc = 0x51B156;
                continue;
            }
            0x51B156 => {
                ecx = self.m.r32(ecx.wrapping_add(0x34));
                eax = ecx.wrapping_sub(1);
                fl_a = eax; fl_b = 0x12;
                if fl_a > fl_b { pc = 0x51B283; continue; }
                pc = 0x51B165;
                continue;
            }
            0x51B165 => {
                eax = (self.m.r8(eax.wrapping_add(0x51B298)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51B288));
                continue;
            }
            0x51B173 => {
                fl_a = self.m.r32(esi.wrapping_add(0x258)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51B247; continue; }
                pc = 0x51B180;
                continue;
            }
            0x51B180 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD964)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x51B1A2; continue; }
                pc = 0x51B18F;
                continue;
            }
            0x51B18F => {
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x31;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51B1A2; continue; }
                pc = 0x51B198;
                continue;
            }
            0x51B198 => {
                self.m.w32(esi.wrapping_add(0x250), (0));
                pc = 0x51B1A2;
                continue;
            }
            0x51B1A2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x250)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51B247; continue; }
                pc = 0x51B1AF;
                continue;
            }
            0x51B1AF => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD96C)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51B217; continue; }
                pc = 0x51B1BB;
                continue;
            }
            0x51B1BB => {
                edx = self.m.r32(eax.wrapping_add(0x510));
                eax = (eax & !0xFF) | (((self.m.r8(edx.wrapping_add(0x434A)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x51B1DF; continue; }
                pc = 0x51B1CB;
                continue;
            }
            0x51B1CB => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                fl_a = eax; fl_b = 0x3333;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51B205; continue; }
                pc = 0x51B1D8;
                continue;
            }
            0x51B1D8 => {
                eax = 0x3333;
                pc = 0x51B211;
                continue;
            }
            0x51B1DF => {
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((1) & 0xFF);
                eax = self.m.r32(esi.wrapping_add(0x24C));
                if fl_a != fl_b { pc = 0x51B1F7; continue; }
                pc = 0x51B1E9;
                continue;
            }
            0x51B1E9 => {
                fl_a = eax; fl_b = 0x8000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51B205; continue; }
                pc = 0x51B1F0;
                continue;
            }
            0x51B1F0 => {
                eax = 0x8000;
                pc = 0x51B211;
                continue;
            }
            0x51B1F7 => {
                fl_a = eax; fl_b = 0xC000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51B205; continue; }
                pc = 0x51B1FE;
                continue;
            }
            0x51B1FE => {
                eax = 0xC000;
                pc = 0x51B211;
                continue;
            }
            0x51B205 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x51B211; continue; }
                pc = 0x51B20C;
                continue;
            }
            0x51B20C => {
                eax = 0x10000;
                pc = 0x51B211;
                continue;
            }
            0x51B211 => {
                self.m.w32(esi.wrapping_add(0x24C), (eax));
                pc = 0x51B217;
                continue;
            }
            0x51B217 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B21E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B21E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B120, 0x51B21E);
                fl_a = self.m.r32(esi.wrapping_add(0x1A8)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51B234; continue; }
                pc = 0x51B227;
                continue;
            }
            0x51B227 => {
                eax = 0x20000;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x24C));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x24C)));
                pc = 0x51B23A;
                continue;
            }
            0x51B234 => {
                eax = self.m.r32(esi.wrapping_add(0x24C));
                pc = 0x51B23A;
                continue;
            }
            0x51B23A => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B247);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5199b0(&mut r) { self.gen_bt.push(0x51B247); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B120, 0x51B247);
                pc = 0x51B247;
                continue;
            }
            0x51B247 => {
                eax = 1;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B24E => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B255);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B255); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B120, 0x51B255);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B25C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51a680(&mut r) { self.gen_bt.push(0x51B25C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B120, 0x51B25C);
                eax = 1;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B263 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B26A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B26A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B120, 0x51B26A);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B271);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b640(&mut r) { self.gen_bt.push(0x51B271); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B120, 0x51B271);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B273 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B27A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B27A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B120, 0x51B27A);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B281);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b520(&mut r) { self.gen_bt.push(0x51B281); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B120, 0x51B281);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B283 => {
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

    /// WA 0x51b2b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51b2b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51B2B0, 0);
        let mut pc = 0x51B2B0u32;
        loop {
            match pc {
            0x51B2B0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B34E; continue; }
                pc = 0x51B2BE;
                continue;
            }
            0x51B2BE => {
                fl_a = self.m.r32(esi.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B34E; continue; }
                pc = 0x51B2CB;
                continue;
            }
            0x51B2CB => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x51B34E; continue; }
                pc = 0x51B2DC;
                continue;
            }
            0x51B2DC => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51B354));
                continue;
            }
            0x51B2E3 => {
                fl_a = self.m.r32(eax.wrapping_add(0x38)); fl_b = 3;
                if fl_a != fl_b { pc = 0x51B34E; continue; }
                pc = 0x51B2E9;
                continue;
            }
            0x51B2E9 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B2F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B2F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B2B0, 0x51B2F0);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B2F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b390(&mut r) { self.gen_bt.push(0x51B2F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B2B0, 0x51B2F7);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B2F9 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B300);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B300); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B2B0, 0x51B300);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B307);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b4c0(&mut r) { self.gen_bt.push(0x51B307); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B2B0, 0x51B307);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B309 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B310);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B310); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B2B0, 0x51B310);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B317);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b520(&mut r) { self.gen_bt.push(0x51B317); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B2B0, 0x51B317);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B319 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFF8;
                eax = eax.wrapping_add(0xFFFFFFF8);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x10;
                if fl_a > fl_b { pc = 0x51B34E; continue; }
                pc = 0x51B324;
                continue;
            }
            0x51B324 => {
                eax = (self.m.r8(eax.wrapping_add(0x51B370)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51B364));
                continue;
            }
            0x51B332 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = (((self.m.r8(ecx.wrapping_add(0x7E40)) as u32)) & 0xFF); fl_b = ((2) & 0xFF);
                if fl_a < fl_b { pc = 0x51B34E; continue; }
                pc = 0x51B33E;
                continue;
            }
            0x51B33E => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B345);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B345); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B2B0, 0x51B345);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B34C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b640(&mut r) { self.gen_bt.push(0x51B34C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B2B0, 0x51B34C);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B34E => {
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

    /// WA 0x51b390 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51b390(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51B390, 0);
        let mut pc = 0x51B390u32;
        loop {
            match pc {
            0x51B390 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = edi;
                if fl_a == fl_b { pc = 0x51B4A1; continue; }
                pc = 0x51B3A7;
                continue;
            }
            0x51B3A7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x28C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x51B4A1; continue; }
                pc = 0x51B3B3;
                continue;
            }
            0x51B3B3 => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ebp = 1;
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x51B4A1; continue; }
                pc = 0x51B3C7;
                continue;
            }
            0x51B3C7 => {
                fl_a = self.m.r32(eax.wrapping_add(0x38)); fl_b = 3;
                if fl_a != fl_b { pc = 0x51B4A1; continue; }
                pc = 0x51B3D1;
                continue;
            }
            0x51B3D1 => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                ecx = self.m.r32(esi.wrapping_add(0x94));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = esp.wrapping_add(0x10);
                self.m.w32(esi.wrapping_add(0x268), (edi));
                self.m.w32(esi.wrapping_add(0x290), (ebp));
                self.m.w32(esi.wrapping_add(0x294), (ebp));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(edx.wrapping_add(0x5C4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B40D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51B40D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B390, 0x51B40D);
                ecx = eax;
                eax = 0x2AAAAAAB;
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
                fl_a = eax; fl_b = 0x28F;
                self.m.w32(esi.wrapping_add(0x248), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51B43C; continue; }
                pc = 0x51B42D;
                continue;
            }
            0x51B42D => {
                edx = 0x10000;
                self.m.w32(esp.wrapping_add(0x10), (edi));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                pc = 0x51B444;
                continue;
            }
            0x51B43C => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x51B444;
                continue;
            }
            0x51B444 => {
                ebx = self.m.r32(esi.wrapping_add(0x36C));
                ebx = self.m.r32(ebx.wrapping_add(0x34));
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                let addo = 0xFFFFFFFD;
                ebx = ebx.wrapping_add(0xFFFFFFFD);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = 9;
                if fl_a > fl_b { pc = 0x51B487; continue; }
                pc = 0x51B461;
                continue;
            }
            0x51B461 => {
                ebx = (self.m.r8(ebx.wrapping_add(0x51B4B4)) as u32);
                pc = self.m.r32(ebx.wrapping_mul(4).wrapping_add(0x51B4AC));
                continue;
            }
            0x51B46F => {
                ebx = edi.wrapping_mul(8);
                fl_a = ebx; fl_b = edi;
                ebx = ebx.wrapping_sub(edi);
                eax = eax.wrapping_add(ebx.wrapping_mul(2));
                ebx = edx.wrapping_mul(8);
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                ecx = ecx.wrapping_add(ebx.wrapping_mul(2));
                pc = 0x51B487;
                continue;
            }
            0x51B487 => {
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B492);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c3d0(&mut r) { self.gen_bt.push(0x51B492); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B390, 0x51B492);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B497);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x51B497); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B390, 0x51B497);
                eax = ebp;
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B4A1 => {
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
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x51b4c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51b4c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51B4C0, 0);
        let mut pc = 0x51B4C0u32;
        loop {
            match pc {
            0x51B4C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = eax;
                if fl_a == fl_b { pc = 0x51B519; continue; }
                pc = 0x51B4CD;
                continue;
            }
            0x51B4CD => {
                fl_a = self.m.r32(esi.wrapping_add(0x28C)); fl_b = eax;
                if fl_a == fl_b { pc = 0x51B519; continue; }
                pc = 0x51B4D5;
                continue;
            }
            0x51B4D5 => {
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = self.m.r32(ecx.wrapping_add(0x30)); fl_b = 3;
                if fl_a != fl_b { pc = 0x51B519; continue; }
                pc = 0x51B4E1;
                continue;
            }
            0x51B4E1 => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0x268), (eax));
                self.m.w32(esi.wrapping_add(0x248), (eax));
                self.m.w32(esi.wrapping_add(0x290), (1));
                self.m.w32(esi.wrapping_add(0x294), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B50D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c390(&mut r) { self.gen_bt.push(0x51B50D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B4C0, 0x51B50D);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B512);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x51B512); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B4C0, 0x51B512);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B519 => {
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

    /// WA 0x51b520 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51b520(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51B520, 0);
        let mut pc = 0x51B520u32;
        loop {
            match pc {
            0x51B520 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x51B635; continue; }
                pc = 0x51B532;
                continue;
            }
            0x51B532 => {
                fl_a = self.m.r32(esi.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B635; continue; }
                pc = 0x51B53F;
                continue;
            }
            0x51B53F => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 2;
                if fl_a != fl_b { pc = 0x51B635; continue; }
                pc = 0x51B54F;
                continue;
            }
            0x51B54F => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x34;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51B57F; continue; }
                pc = 0x51B55E;
                continue;
            }
            0x51B55E => {
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B57F; continue; }
                pc = 0x51B564;
                continue;
            }
            0x51B564 => {
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD96D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51B57F; continue; }
                pc = 0x51B56D;
                continue;
            }
            0x51B56D => {
                ecx = self.m.r32(esi.wrapping_add(0x284));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x288));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51B635; continue; }
                pc = 0x51B57F;
                continue;
            }
            0x51B57F => {
                edi = 1;
                let addo = edi;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(edi)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x284));
                self.m.w32(esi.wrapping_add(0x268), (0));
                self.m.w32(esi.wrapping_add(0x248), (0));
                self.m.w32(esi.wrapping_add(0x290), (edi));
                self.m.w32(esi.wrapping_add(0x294), (edi));
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B5D6; continue; }
                pc = 0x51B5B6;
                continue;
            }
            0x51B5B6 => {
                edx = self.m.r32(edx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xD96D)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51B5CA; continue; }
                pc = 0x51B5C2;
                continue;
            }
            0x51B5C2 => {
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x288));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x51B635; continue; }
                pc = 0x51B5CA;
                continue;
            }
            0x51B5CA => {
                ecx = self.m.r32(esi.wrapping_add(0x2C4));
                self.m.w32(esi.wrapping_add(0x294), (ecx));
                pc = 0x51B5D6;
                continue;
            }
            0x51B5D6 => {
                ecx = self.m.r32(eax.wrapping_add(0x30));
                fl_a = ecx; fl_b = 2;
                ecx = ecx.wrapping_sub(2);
                if fl_a != fl_b { pc = 0x51B5F7; continue; }
                pc = 0x51B5DE;
                continue;
            }
            0x51B5DE => {
                ecx = self.m.r32(eax.wrapping_add(0x38));
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                if fl_a == fl_b { pc = 0x51B5ED; continue; }
                pc = 0x51B5E5;
                continue;
            }
            0x51B5E5 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                if fl_a == fl_b { pc = 0x51B616; continue; }
                pc = 0x51B5E9;
                continue;
            }
            0x51B5E9 => {
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                if fl_a != fl_b { pc = 0x51B5F7; continue; }
                pc = 0x51B5ED;
                continue;
            }
            0x51B5ED => {
                self.m.w32(esi.wrapping_add(0x248), (0xCCC));
                pc = 0x51B5F7;
                continue;
            }
            0x51B5F7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B5FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c390(&mut r) { self.gen_bt.push(0x51B5FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B520, 0x51B5FC);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B603);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f1c0(&mut r) { self.gen_bt.push(0x51B603); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B520, 0x51B603);
                fl_a = self.m.r32(esi.wrapping_add(0x294)); fl_b = edi;
                if fl_a != fl_b { pc = 0x51B610; continue; }
                pc = 0x51B60B;
                continue;
            }
            0x51B60B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B610);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x51B610); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B520, 0x51B610);
                pc = 0x51B610;
                continue;
            }
            0x51B610 => {
                eax = edi;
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
            0x51B616 => {
                ecx = self.m.r32(eax.wrapping_add(0x40));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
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
                self.m.w32(esi.wrapping_add(0x248), (eax));
                pc = 0x51B5F7;
                continue;
            }
            0x51B635 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x51b640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51b640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51B640, 0);
        let mut pc = 0x51B640u32;
        loop {
            match pc {
            0x51B640 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x170)); fl_b = esi;
                if fl_a == fl_b { pc = 0x51B7B1; continue; }
                pc = 0x51B655;
                continue;
            }
            0x51B655 => {
                fl_a = self.m.r32(edi.wrapping_add(0x28C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x51B7B1; continue; }
                pc = 0x51B661;
                continue;
            }
            0x51B661 => {
                eax = self.m.r32(edi.wrapping_add(0x36C));
                ecx = 4;
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x51B7B1; continue; }
                pc = 0x51B675;
                continue;
            }
            0x51B675 => {
                edx = 1;
                let addo = edx;
                { let v = (self.m.r32(edi.wrapping_add(0x284)).wrapping_add(edx)); self.m.w32(edi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x284)); fl_b = addo;
                self.m.w32(edi.wrapping_add(0x268), (esi));
                self.m.w32(edi.wrapping_add(0x248), (esi));
                self.m.w32(edi.wrapping_add(0x290), (edx));
                self.m.w32(edi.wrapping_add(0x294), (edx));
                ebx = (ebx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x51B780; continue; }
                pc = 0x51B6A3;
                continue;
            }
            0x51B6A3 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51B780; continue; }
                pc = 0x51B6B2;
                continue;
            }
            0x51B6B2 => {
                eax = (self.m.r8(eax.wrapping_add(0x51B7D8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51B7BC));
                continue;
            }
            0x51B6C0 => {
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7764));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B6E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51B6E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B640, 0x51B6E5);
                pc = 0x51B780;
                continue;
            }
            0x51B6EA => {
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x771C));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B70F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51B70F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B640, 0x51B70F);
                pc = 0x51B780;
                continue;
            }
            0x51B711 => {
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = 0x79;
                if fl_a != fl_b { pc = 0x51B736; continue; }
                pc = 0x51B717;
                continue;
            }
            0x51B717 => {
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B724);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51B724); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B640, 0x51B724);
                ecx = self.m.r32(edi.wrapping_add(0x368));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x180; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B736);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51B736); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B640, 0x51B736);
                pc = 0x51B736;
                continue;
            }
            0x51B736 => {
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7730));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B75B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51B75B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B640, 0x51B75B);
                pc = 0x51B780;
                continue;
            }
            0x51B75D => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x44; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B76D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x51B76D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B640, 0x51B76D);
                pc = 0x51B780;
                continue;
            }
            0x51B76F => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x65;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51B780; continue; }
                pc = 0x51B77E;
                continue;
            }
            0x51B77E => {
                ebx = (ebx & !0xFF) | ((1) & 0xFF);
                pc = 0x51B780;
                continue;
            }
            0x51B780 => {
                ebp = self.m.r32(edi.wrapping_add(0x44));
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B78A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51c390(&mut r) { self.gen_bt.push(0x51B78A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B640, 0x51B78A);
                fl_a = (((ebx & 0xFF) & (ebx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x51B7A6; continue; }
                pc = 0x51B78E;
                continue;
            }
            0x51B78E => {
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x51B7A6; continue; }
                pc = 0x51B793;
                continue;
            }
            0x51B793 => {
                eax = self.m.r32(edi.wrapping_add(0x284));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x288));
                if fl_a != fl_b { pc = 0x51B7A6; continue; }
                pc = 0x51B7A1;
                continue;
            }
            0x51B7A1 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B7A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e710(&mut r) { self.gen_bt.push(0x51B7A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B640, 0x51B7A6);
                pc = 0x51B7A6;
                continue;
            }
            0x51B7A6 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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
            0x51B7B1 => {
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

    /// WA 0x51b7f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_51b7f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x51B7F0, 0);
        let mut pc = 0x51B7F0u32;
        loop {
            match pc {
            0x51B7F0 => {
                fl_a = esp; fl_b = 0x3A4;
                esp = esp.wrapping_sub(0x3A4);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x44));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x36C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x6E;
                eax = eax.wrapping_sub(0x6E);
                self.m.w32(esp.wrapping_add(0x14), (edi));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if fl_a == fl_b { pc = 0x51BF29; continue; }
                pc = 0x51B818;
                continue;
            }
            0x51B818 => {
                fl_a = eax; fl_b = 3;
                eax = eax.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x51BF29; continue; }
                pc = 0x51B821;
                continue;
            }
            0x51B821 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x51BEF8; continue; }
                pc = 0x51B82A;
                continue;
            }
            0x51B82A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1E7;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51B869; continue; }
                pc = 0x51B83C;
                continue;
            }
            0x51B83C => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = ebx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B847);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x51B847); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51B847);
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(0xC));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B85F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51B85F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51B85F);
                fl_a = self.m.r32(esp.wrapping_add(0x30)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x51BF34; continue; }
                pc = 0x51B869;
                continue;
            }
            0x51B869 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                let addo = 0xFFFFFF9C;
                eax = eax.wrapping_add(0xFFFFFF9C);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x27;
                if fl_a > fl_b { pc = 0x51BF34; continue; }
                pc = 0x51B878;
                continue;
            }
            0x51B878 => {
                eax = (self.m.r8(eax.wrapping_add(0x51BF50)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51BF40));
                continue;
            }
            0x51B886 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = self.m.r32(ecx.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51B8AF; continue; }
                pc = 0x51B897;
                continue;
            }
            0x51B897 => {
                fl_a = self.m.r32(esi.wrapping_add(0x330)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x51B8AF; continue; }
                pc = 0x51B89F;
                continue;
            }
            0x51B89F => {
                ebx = self.m.r32(esi.wrapping_add(0x1E0));
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x1DC));
                ebx = ebx.wrapping_sub(self.m.r32(esi.wrapping_add(0x1DC)));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                pc = 0x51B8AF;
                continue;
            }
            0x51B8AF => {
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51BA0D; continue; }
                pc = 0x51B8BC;
                continue;
            }
            0x51B8BC => {
                fl_a = self.m.r32(esi.wrapping_add(0x28C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51BA0D; continue; }
                pc = 0x51B8C9;
                continue;
            }
            0x51B8C9 => {
                ecx = self.m.r32(esi.wrapping_add(0x100));
                edi = self.m.r32(esi.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0x9C);
                edi = edi.wrapping_mul(0x51C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4128)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51BA0D; continue; }
                pc = 0x51B8F1;
                continue;
            }
            0x51B8F1 => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                ebp = 1;
                if fl_a > fl_b { pc = 0x51BA8A; continue; }
                pc = 0x51B90B;
                continue;
            }
            0x51B90B => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51BF78));
                continue;
            }
            0x51B912 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFA;
                eax = eax.wrapping_add(0xFFFFFFFA);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xB;
                if fl_a > fl_b { pc = 0x51BA8A; continue; }
                pc = 0x51B921;
                continue;
            }
            0x51B921 => {
                eax = (self.m.r8(eax.wrapping_add(0x51BF9C)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x51BF88));
                continue;
            }
            0x51B92F => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51B939; continue; }
                pc = 0x51B933;
                continue;
            }
            0x51B933 => {
                self.m.w32(esi.wrapping_add(0x1A8), (ebx));
                pc = 0x51B939;
                continue;
            }
            0x51B939 => {
                eax = esi;
                self.m.w32(esi.wrapping_add(0x248), (0));
                self.m.w32(esi.wrapping_add(0x290), (ebp));
                self.m.w32(esi.wrapping_add(0x294), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B956);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51B956); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51B956);
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x70; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B961);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51B961); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51B961);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B96C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f970(&mut r) { self.gen_bt.push(0x51B96C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51B96C);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51B977 => {
                fl_a = edx; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BA69; continue; }
                pc = 0x51B980;
                continue;
            }
            0x51B980 => {
                fl_a = edx; fl_b = 0x1F;
                edx = (edx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                edi = esi.wrapping_add(0x2E4);
                ebx = esi.wrapping_add(0x2E0);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B99A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f510(&mut r) { self.gen_bt.push(0x51B99A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51B99A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51BA65; continue; }
                pc = 0x51B9A2;
                continue;
            }
            0x51B9A2 => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(ebx);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B9B3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x51B9B3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51B9B3);
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x51BA0D;
                continue;
            }
            0x51B9B9 => {
                fl_a = edx; fl_b = 0x21;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51B9CB; continue; }
                pc = 0x51B9BE;
                continue;
            }
            0x51B9BE => {
                fl_a = self.m.r32(esi.wrapping_add(0x2EC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51BA8A; continue; }
                pc = 0x51B9CB;
                continue;
            }
            0x51B9CB => {
                fl_a = edx; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BA69; continue; }
                pc = 0x51B9D4;
                continue;
            }
            0x51B9D4 => {
                edx = (((self.m.r16(esi.wrapping_add(0x2E6)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(esi.wrapping_add(0x2E2)) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2EC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51B9F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f350(&mut r) { self.gen_bt.push(0x51B9F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51B9F0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51BA69; continue; }
                pc = 0x51B9F4;
                continue;
            }
            0x51B9F4 => {
                ecx = self.m.r32(esi.wrapping_add(0x2E4));
                edx = self.m.r32(esi.wrapping_add(0x2E0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BA0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x51BA0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BA0D);
                pc = 0x51BA0D;
                continue;
            }
            0x51BA0D => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x30;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51BF34; continue; }
                pc = 0x51BA20;
                continue;
            }
            0x51BA20 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51BF34; continue; }
                pc = 0x51BA28;
                continue;
            }
            0x51BA28 => {
                self.m.w32(esi.wrapping_add(0x1A8), (ebx));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BA39 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(eax.wrapping_add(0x38)); fl_b = 3;
                if fl_a != fl_b { pc = 0x51BA8A; continue; }
                pc = 0x51BA43;
                continue;
            }
            0x51BA43 => {
                ecx = eax;
                fl_a = self.m.r32(ecx.wrapping_add(0xA4)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x51BA69; continue; }
                pc = 0x51BA4D;
                continue;
            }
            0x51BA4D => {
                pc = 0x51BA8A;
                continue;
            }
            0x51BA4F => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_a = self.m.r32(eax.wrapping_add(0x38)); fl_b = 2;
                if fl_a != fl_b { pc = 0x51BA8A; continue; }
                pc = 0x51BA59;
                continue;
            }
            0x51BA59 => {
                ecx = eax;
                fl_a = self.m.r32(ecx.wrapping_add(0xA4)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x51BA8A; continue; }
                pc = 0x51BA63;
                continue;
            }
            0x51BA63 => {
                pc = 0x51BA69;
                continue;
            }
            0x51BA65 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x51BA69;
                continue;
            }
            0x51BA69 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0x103;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BA8A; continue; }
                pc = 0x51BA7D;
                continue;
            }
            0x51BA7D => {
                fl_a = self.m.r32(esi.wrapping_add(0x2E8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51B9F4; continue; }
                pc = 0x51BA8A;
                continue;
            }
            0x51BA8A => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x67;
                if fl_a == fl_b { pc = 0x51BAAA; continue; }
                pc = 0x51BA92;
                continue;
            }
            0x51BA92 => {
                fl_a = eax; fl_b = 0x64;
                if fl_a != fl_b { pc = 0x51BA9F; continue; }
                pc = 0x51BA97;
                continue;
            }
            0x51BA97 => {
                fl_a = edx; fl_b = 0x1C0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51BAAA; continue; }
                pc = 0x51BA9F;
                continue;
            }
            0x51BA9F => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x67; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BAAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51BAAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BAAA);
                pc = 0x51BAAA;
                continue;
            }
            0x51BAAA => {
                eax = self.m.r32(esi.wrapping_add(0x36C));
                let addo = ebp;
                { let v = (self.m.r32(esi.wrapping_add(0x284)).wrapping_add(ebp)); self.m.w32(esi.wrapping_add(0x284), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x284)); fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = 3;
                if fl_a == fl_b { pc = 0x51BACA; continue; }
                pc = 0x51BABC;
                continue;
            }
            0x51BABC => {
                fl_a = self.m.r32(esi.wrapping_add(0x170)); fl_b = 0x24;
                if fl_a == fl_b { pc = 0x51BACA; continue; }
                pc = 0x51BAC5;
                continue;
            }
            0x51BAC5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BACA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50d450(&mut r) { self.gen_bt.push(0x51BACA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BACA);
                pc = 0x51BACA;
                continue;
            }
            0x51BACA => {
                eax = esi;
                self.m.w32(esi.wrapping_add(0x248), (0));
                self.m.w32(esi.wrapping_add(0x290), (ebp));
                self.m.w32(esi.wrapping_add(0x294), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BAE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546af0(&mut r) { self.gen_bt.push(0x51BAE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BAE7);
                eax = self.m.r32(esi.wrapping_add(0x36C));
                ecx = self.m.r32(eax.wrapping_add(0x30));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x51BC79; continue; }
                pc = 0x51BAFC;
                continue;
            }
            0x51BAFC => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51BFA8));
                continue;
            }
            0x51BB03 => {
                ecx = self.m.r32(eax.wrapping_add(0x38));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if fl_a > fl_b { pc = 0x51BB29; continue; }
                pc = 0x51BB0E;
                continue;
            }
            0x51BB0E => {
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51BFB8));
                continue;
            }
            0x51BB15 => {
                ecx = self.m.r32(eax.wrapping_add(0x3C));
                self.m.w32(esi.wrapping_add(0x294), (ecx));
                pc = 0x51BB1E;
                continue;
            }
            0x51BB1E => {
                { let v = 0x69; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51BB20;
                continue;
            }
            0x51BB20 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BB29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51BB29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BB29);
                pc = 0x51BB29;
                continue;
            }
            0x51BB29 => {
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(ecx.wrapping_add(0x34));
                let addo = 0xFFFFFFFE;
                eax = eax.wrapping_add(0xFFFFFFFE);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xA;
                if fl_a > fl_b { pc = 0x51BC79; continue; }
                pc = 0x51BB3E;
                continue;
            }
            0x51BB3E => {
                edx = (self.m.r8(eax.wrapping_add(0x51BFD4)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x51BFC8));
                continue;
            }
            0x51BB4C => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BB54);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x51BB54); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BB54);
                ecx = self.m.r32(esi.wrapping_add(0xFC));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                fl_a = eax & 0x10000; fl_b = 0;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x51BB7C; continue; }
                pc = 0x51BB73;
                continue;
            }
            0x51BB73 => {
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x772C));
                pc = 0x51BB83;
                continue;
            }
            0x51BB7C => {
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x77C4));
                pc = 0x51BB83;
                continue;
            }
            0x51BB83 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BB89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_515020(&mut r) { self.gen_bt.push(0x51BB89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BB89);
                ecx = self.m.r32(esi.wrapping_add(0x36C));
                eax = self.m.r32(ecx.wrapping_add(0x40));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51BBB7; continue; }
                pc = 0x51BB96;
                continue;
            }
            0x51BB96 => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                ecx = eax;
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
                self.m.w32(esi.wrapping_add(0x248), (eax));
                pc = 0x51BB1E;
                continue;
            }
            0x51BBB7 => {
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51BB20;
                continue;
            }
            0x51BBBE => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x48; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BBCC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x51BBCC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BBCC);
                pc = 0x51BC79;
                continue;
            }
            0x51BBD1 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BBDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5150d0(&mut r) { self.gen_bt.push(0x51BBDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BBDF);
                pc = 0x51BC79;
                continue;
            }
            0x51BBE4 => {
                fl_a = self.m.r32(eax.wrapping_add(0x34)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51BBF6; continue; }
                pc = 0x51BBEA;
                continue;
            }
            0x51BBEA => {
                ecx = self.m.r32(esi.wrapping_add(0x2C4));
                self.m.w32(esi.wrapping_add(0x294), (ecx));
                pc = 0x51BBF6;
                continue;
            }
            0x51BBF6 => {
                ecx = self.m.r32(eax.wrapping_add(0x38));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                if fl_a == fl_b { pc = 0x51BC05; continue; }
                pc = 0x51BBFD;
                continue;
            }
            0x51BBFD => {
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                if fl_a == fl_b { pc = 0x51BC13; continue; }
                pc = 0x51BC01;
                continue;
            }
            0x51BC01 => {
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                if fl_a != fl_b { pc = 0x51BC79; continue; }
                pc = 0x51BC05;
                continue;
            }
            0x51BC05 => {
                self.m.w32(esi.wrapping_add(0x248), (0xCCC));
                { let v = 0x69; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51BC70;
                continue;
            }
            0x51BC13 => {
                ecx = self.m.r32(eax.wrapping_add(0x40));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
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
                self.m.w32(esi.wrapping_add(0x248), (eax));
                pc = 0x51BC30;
                continue;
            }
            0x51BC30 => {
                { let v = 0x69; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51BC70;
                continue;
            }
            0x51BC34 => {
                eax = self.m.r32(eax.wrapping_add(0x34));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x17;
                if fl_a > fl_b { pc = 0x51BC79; continue; }
                pc = 0x51BC3F;
                continue;
            }
            0x51BC3F => {
                ecx = (self.m.r8(eax.wrapping_add(0x51BFEC)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x51BFE0));
                continue;
            }
            0x51BC4D => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1C0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BC6A; continue; }
                pc = 0x51BC5F;
                continue;
            }
            0x51BC5F => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x64;
                eax = 0x8A;
                if fl_a == fl_b { pc = 0x51BC6F; continue; }
                pc = 0x51BC6A;
                continue;
            }
            0x51BC6A => {
                eax = 0x69;
                pc = 0x51BC6F;
                continue;
            }
            0x51BC6F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x51BC70;
                continue;
            }
            0x51BC70 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BC79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51BC79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BC79);
                pc = 0x51BC79;
                continue;
            }
            0x51BC79 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x51BC83; continue; }
                pc = 0x51BC7D;
                continue;
            }
            0x51BC7D => {
                self.m.w32(esi.wrapping_add(0x1A8), (ebx));
                pc = 0x51BC83;
                continue;
            }
            0x51BC83 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BC8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f970(&mut r) { self.gen_bt.push(0x51BC8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BC8E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BC99 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BC9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b120(&mut r) { self.gen_bt.push(0x51BC9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BC9E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51BCB4; continue; }
                pc = 0x51BCA2;
                continue;
            }
            0x51BCA2 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BCA9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f970(&mut r) { self.gen_bt.push(0x51BCA9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BCA9);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BCB4 => {
                ebx = esi.wrapping_add(0xE8);
                esi = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(esi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x51BF34; continue; }
                pc = 0x51BCCD;
                continue;
            }
            0x51BCCD => {
                ecx = self.m.r32(esi.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BF34; continue; }
                pc = 0x51BCDF;
                continue;
            }
            0x51BCDF => {
                esi = self.m.r32(esi.wrapping_add(0xC));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x51BF34; continue; }
                pc = 0x51BCEA;
                continue;
            }
            0x51BCEA => {
                edx = self.m.r32(ebx);
                edx = self.m.r32(edx);
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BCFC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51BCFC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BCFC);
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BD17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x51BD17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BD17);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BD22 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                edx = self.m.r32(eax.wrapping_add(0x24));
                edi = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = edi; fl_b = 2;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BED5; continue; }
                pc = 0x51BD37;
                continue;
            }
            0x51BD37 => {
                ebx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x51BDE3; continue; }
                pc = 0x51BD43;
                continue;
            }
            0x51BD43 => {
                fl_a = edi; fl_b = 0x1CE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BDB2; continue; }
                pc = 0x51BD4B;
                continue;
            }
            0x51BD4B => {
                ecx = edx;
                let addo = 0xE8;
                esi = esi.wrapping_add(0xE8);
                fl_a = esi; fl_b = addo;
                fl_a = (((self.m.r8(ecx.wrapping_add(0xF348)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x51BF34; continue; }
                pc = 0x51BD5F;
                continue;
            }
            0x51BD5F => {
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                fl_a = edx; fl_b = self.m.r32(ecx.wrapping_add(0xF344));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BF34; continue; }
                pc = 0x51BD71;
                continue;
            }
            0x51BD71 => {
                edi = self.m.r32(eax.wrapping_add(0xC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x51BF34; continue; }
                pc = 0x51BD7C;
                continue;
            }
            0x51BD7C => {
                eax = self.m.r32(esi);
                eax = self.m.r32(eax);
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BD8E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51BD8E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BD8E);
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BDA7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546360(&mut r) { self.gen_bt.push(0x51BDA7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BDA7);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BDB2 => {
                fl_a = edi; fl_b = 0x2B;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x51BF34; continue; }
                pc = 0x51BDBB;
                continue;
            }
            0x51BDBB => {
                { let v = 0x710; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x4624), (6));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BDCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_593180(&mut r) { self.gen_bt.push(0x51BDCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BDCF);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(ecx.wrapping_add(0x7EF4), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BDE3 => {
                fl_a = edi; fl_b = 0x17A;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BE2B; continue; }
                pc = 0x51BDEB;
                continue;
            }
            0x51BDEB => {
                fl_a = self.m.r32(esi.wrapping_add(0x2E8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x51BE2B; continue; }
                pc = 0x51BDF4;
                continue;
            }
            0x51BDF4 => {
                fl_a = edi; fl_b = 0x181;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BE07; continue; }
                pc = 0x51BDFC;
                continue;
            }
            0x51BDFC => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BE03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565a80(&mut r) { self.gen_bt.push(0x51BE03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BE03);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51BE2B; continue; }
                pc = 0x51BE07;
                continue;
            }
            0x51BE07 => {
                edx = self.m.r32(esi.wrapping_add(0x2E4));
                eax = self.m.r32(esi.wrapping_add(0x2E0));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BE20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x51BE20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BE20);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BE2B => {
                fl_a = self.m.r32(ebx.wrapping_add(0x30)); fl_b = 4;
                if fl_a != fl_b { pc = 0x51BED5; continue; }
                pc = 0x51BE35;
                continue;
            }
            0x51BE35 => {
                ecx = ebx;
                eax = self.m.r32(ecx.wrapping_add(0x34));
                fl_a = eax; fl_b = 0xA;
                if fl_a == fl_b { pc = 0x51BE9A; continue; }
                pc = 0x51BE3F;
                continue;
            }
            0x51BE3F => {
                fl_a = eax; fl_b = 0x11;
                if fl_a != fl_b { pc = 0x51BED5; continue; }
                pc = 0x51BE48;
                continue;
            }
            0x51BE48 => {
                fl_a = edi; fl_b = 0x21;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x51BE56; continue; }
                pc = 0x51BE4D;
                continue;
            }
            0x51BE4D => {
                fl_a = self.m.r32(esi.wrapping_add(0x2EC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x51BED5; continue; }
                pc = 0x51BE56;
                continue;
            }
            0x51BE56 => {
                edx = (((self.m.r16(esi.wrapping_add(0x2E6)) as u32) as u16 as i16 as i32) as u32);
                eax = (((self.m.r16(esi.wrapping_add(0x2E2)) as u32) as u16 as i16 as i32) as u32);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2EC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BE72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f350(&mut r) { self.gen_bt.push(0x51BE72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BE72);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51BED5; continue; }
                pc = 0x51BE76;
                continue;
            }
            0x51BE76 => {
                ecx = self.m.r32(esi.wrapping_add(0x2E4));
                edx = self.m.r32(esi.wrapping_add(0x2E0));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BE8F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x51BE8F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BE8F);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BE9A => {
                fl_a = edi; fl_b = 0x1F;
                eax = (eax & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                ebp = esi.wrapping_add(0x2E4);
                ebx = esi.wrapping_add(0x2E0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BEB4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f510(&mut r) { self.gen_bt.push(0x51BEB4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BEB4);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x51BED5; continue; }
                pc = 0x51BEB8;
                continue;
            }
            0x51BEB8 => {
                ecx = self.m.r32(ebp);
                edx = self.m.r32(ebx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BECA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546db0(&mut r) { self.gen_bt.push(0x51BECA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BECA);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BED5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BEDA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51b2b0(&mut r) { self.gen_bt.push(0x51BEDA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BEDA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x51BCB4; continue; }
                pc = 0x51BEE2;
                continue;
            }
            0x51BEE2 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BEED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_51f970(&mut r) { self.gen_bt.push(0x51BEED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BEED);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BEF8 => {
                fl_a = self.m.r32(esi.wrapping_add(0x250)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x51BF34; continue; }
                pc = 0x51BF00;
                continue;
            }
            0x51BF00 => {
                fl_a = self.m.r32(esi.wrapping_add(0x258)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x51BF34; continue; }
                pc = 0x51BF08;
                continue;
            }
            0x51BF08 => {
                fl_a = self.m.r32(esi.wrapping_add(0x254)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x51BF34; continue; }
                pc = 0x51BF10;
                continue;
            }
            0x51BF10 => {
                edx = self.m.r32(esi.wrapping_add(0x264));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BF1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5199b0(&mut r) { self.gen_bt.push(0x51BF1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BF1E);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x51BF29 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x51BF34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x51BF34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x51B7F0, 0x51BF34);
                pc = 0x51BF34;
                continue;
            }
            0x51BF34 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A4;
                esp = esp.wrapping_add(0x3A4);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

}
