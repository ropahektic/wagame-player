//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x520150 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520150(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520150, 0);
        let mut pc = 0x520150u32;
        loop {
            match pc {
            0x520150 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520158);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5201c0(&mut r) { self.gen_bt.push(0x520158); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520150, 0x520158);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x520168; continue; }
                pc = 0x52015F;
                continue;
            }
            0x52015F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520165);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x520165); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520150, 0x520165);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x520168;
                continue;
            }
            0x520168 => {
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

    /// WA 0x520170 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520170(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520170, 0);
        let mut pc = 0x520170u32;
        loop {
            match pc {
            0x520170 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52017F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x52017F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520170, 0x52017F);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0x13) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = ebx.wrapping_add(0xFC);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x54;
                self.m.w32(esi.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5201A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5201A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520170, 0x5201A3);
                ecx = self.m.r32(ebx.wrapping_add(0x150));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5201B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5201B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520170, 0x5201B0);
                eax = edi.wrapping_sub(0x53);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5201c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5201c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5201C0, 0);
        let mut pc = 0x5201C0u32;
        loop {
            match pc {
            0x5201C0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x664530));
                self.m.w32(esp.wrapping_add(0x10), (0));
                eax = self.m.r32(esi.wrapping_add(0x104));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5201FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x5201FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5201C0, 0x5201FF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520204);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_521790(&mut r) { self.gen_bt.push(0x520204); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5201C0, 0x520204);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520209);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_521740(&mut r) { self.gen_bt.push(0x520209); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5201C0, 0x520209);
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x10), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520218);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x520218); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5201C0, 0x520218);
                ecx = self.m.r32(esp.wrapping_add(8));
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

    /// WA 0x520230 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520230(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520230, 0);
        let mut pc = 0x520230u32;
        loop {
            match pc {
            0x520230 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                edi = ecx;
                { let v = 0x3A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520243);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x520243); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520230, 0x520243);
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = 0x89;
                if fl_a == fl_b { pc = 0x52025A; continue; }
                pc = 0x52024C;
                continue;
            }
            0x52024C => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x89; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52025A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52025A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520230, 0x52025A);
                pc = 0x52025A;
                continue;
            }
            0x52025A => {
                edi = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0x24));
                fl_a = (((self.m.r8(eax.wrapping_add(0xD92C)) as u32)) & 0xFF); fl_b = ((0x14) & 0xFF);
                if fl_a >= fl_b { pc = 0x520273; continue; }
                pc = 0x520269;
                continue;
            }
            0x520269 => {
                self.m.w32(edi.wrapping_add(0x72E8), (1));
                pc = 0x520273;
                continue;
            }
            0x520273 => {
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

    /// WA 0x520280 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520280(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520280, 0);
        let mut pc = 0x520280u32;
        loop {
            match pc {
            0x520280 => {
                fl_a = self.m.r32(eax.wrapping_add(0xB0)); fl_b = 0;
                ecx = self.m.r32(eax.wrapping_add(0x84));
                edx = self.m.r32(eax.wrapping_add(0x88));
                if fl_a == fl_b { pc = 0x52029E; continue; }
                pc = 0x520295;
                continue;
            }
            0x520295 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52029D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x52029D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520280, 0x52029D);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52029E => {
                fl_a = self.m.r32(eax.wrapping_add(0x148)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5202B0; continue; }
                pc = 0x5202A7;
                continue;
            }
            0x5202A7 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5202AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x5202AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520280, 0x5202AF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5202B0 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5202B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x5202B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520280, 0x5202B8);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5202c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5202c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5202C0, 0);
        let mut pc = 0x5202C0u32;
        loop {
            match pc {
            0x5202C0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi.wrapping_add(0x88));
                edx = self.m.r32(esi.wrapping_add(0x30));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x84));
                fl_a = ecx; fl_b = self.m.r32(edi.wrapping_add(0x84));
                ecx = ecx.wrapping_sub(self.m.r32(edi.wrapping_add(0x84)));
                fl_a = eax; fl_b = self.m.r32(edi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(edi.wrapping_add(0x88)));
                fl_a = edx; fl_b = 3;
                edx = edx.wrapping_sub(3);
                if fl_a == fl_b { pc = 0x520364; continue; }
                pc = 0x5202E8;
                continue;
            }
            0x5202E8 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x520335; continue; }
                pc = 0x5202ED;
                continue;
            }
            0x5202ED => {
                fl_a = eax; fl_b = 0x80000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x520335; continue; }
                pc = 0x5202F4;
                continue;
            }
            0x5202F4 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5202FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x5202FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5202C0, 0x5202FB);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x520335; continue; }
                pc = 0x520307;
                continue;
            }
            0x520307 => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520315);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520315); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5202C0, 0x520315);
                esi = self.m.r32(esi.wrapping_add(0x94));
                self.m.w32(edi.wrapping_add(0x94), (esi));
                self.m.w32(edi.wrapping_add(0x90), (0));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x520335 => {
                eax = self.m.r32(edi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x7E;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52035D; continue; }
                pc = 0x52033D;
                continue;
            }
            0x52033D => {
                fl_a = eax; fl_b = 0x81;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52034B; continue; }
                pc = 0x520344;
                continue;
            }
            0x520344 => {
                fl_a = eax; fl_b = 0x89;
                if fl_a != fl_b { pc = 0x52035D; continue; }
                pc = 0x52034B;
                continue;
            }
            0x52034B => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520358);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff720(&mut r) { self.gen_bt.push(0x520358); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5202C0, 0x520358);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52035D => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x520364 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(esi.wrapping_add(0x90));
                edx = self.m.r32(edx.wrapping_add(0x44));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520378);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520378); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5202C0, 0x520378);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                eax = (ecx & 0xFF);
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5203A3)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x778C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5203C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5216d0(&mut r) { self.gen_bt.push(0x5203C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5202C0, 0x5203C5);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x5203d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5203d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5203D0, 0);
        let mut pc = 0x5203D0u32;
        loop {
            match pc {
            0x5203D0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                eax = self.m.r32(edi.wrapping_add(0x90));
                ebx = self.m.r32(edi.wrapping_add(0x94));
                ecx = self.m.r32(edi.wrapping_add(0x84));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebp = eax;
                eax = self.m.r32(edi.wrapping_add(0x44));
                ebp = ebp ^ edx;
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = edx;
                ebp = ebp.wrapping_sub(edx);
                let addo = 0xFFFFFF82;
                eax = eax.wrapping_add(0xFFFFFF82);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0xB;
                edx = esi.wrapping_add(ebp.wrapping_mul(1));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                if fl_a > fl_b { pc = 0x52066B; continue; }
                pc = 0x52040F;
                continue;
            }
            0x52040F => {
                eax = (self.m.r8(eax.wrapping_add(0x520728)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x52071C));
                continue;
            }
            0x52041D => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x52047F; continue; }
                pc = 0x520426;
                continue;
            }
            0x520426 => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x520437; continue; }
                pc = 0x52042B;
                continue;
            }
            0x52042B => {
                fl_a = ebx; fl_b = 0xFFFF0000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52066B; continue; }
                pc = 0x520437;
                continue;
            }
            0x520437 => {
                eax = self.m.r32(edi.wrapping_add(0x88));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520448);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5018f0(&mut r) { self.gen_bt.push(0x520448); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x520448);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x52066B; continue; }
                pc = 0x520450;
                continue;
            }
            0x520450 => {
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = 0x7E;
                if fl_a != fl_b { pc = 0x520461; continue; }
                pc = 0x520456;
                continue;
            }
            0x520456 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x7A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x520461);
                pc = 0x520461;
                continue;
            }
            0x520461 => {
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x90), (ebp));
                self.m.w32(edi.wrapping_add(0x94), (ebp));
                self.m.w32(edi.wrapping_add(0x98), (ebp));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52047F => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x98), (ebp));
                self.m.w32(edi.wrapping_add(0x90), (ebp));
                self.m.w32(edi.wrapping_add(0x94), (ebp));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52049B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x52049B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x52049B);
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5204A7)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                let addo = 0x26;
                edx = edx.wrapping_add(0x26);
                fl_a = edx; fl_b = addo;
                edx = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x76F4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5204CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5216d0(&mut r) { self.gen_bt.push(0x5204CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x5204CC);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5204D6 => {
                fl_a = esi; fl_b = self.m.r32(edi.wrapping_add(0x13C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5204E4; continue; }
                pc = 0x5204DE;
                continue;
            }
            0x5204DE => {
                self.m.w32(edi.wrapping_add(0x13C), (esi));
                pc = 0x5204E4;
                continue;
            }
            0x5204E4 => {
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(0x140));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5204F2; continue; }
                pc = 0x5204EC;
                continue;
            }
            0x5204EC => {
                self.m.w32(edi.wrapping_add(0x140), (ebp));
                pc = 0x5204F2;
                continue;
            }
            0x5204F2 => {
                eax = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = 0x2AAAAAAB;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x128)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x128), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x128)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x128));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x520526; continue; }
                pc = 0x52051C;
                continue;
            }
            0x52051C => {
                self.m.w32(edi.wrapping_add(0x128), (0x10000));
                pc = 0x520526;
                continue;
            }
            0x520526 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax; fl_b = 1;
                if fl_a == fl_b { pc = 0x520534; continue; }
                pc = 0x52052F;
                continue;
            }
            0x52052F => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x520536; continue; }
                pc = 0x520534;
                continue;
            }
            0x520534 => {
                esi = ebp;
                pc = 0x520536;
                continue;
            }
            0x520536 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                edx = (self.m.r8(edx.wrapping_add(0xD926)) as u32);
                let addo = 0xFFF80000;
                esi = esi.wrapping_add(0xFFF80000);
                fl_a = esi; fl_b = addo;
                edx = edx.wrapping_mul(esi);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = 0x38E38E39;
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
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5205A1; continue; }
                pc = 0x520567;
                continue;
            }
            0x520567 => {
                eax = self.m.r32(edi.wrapping_add(0x88));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0x45DC)); fl_b = ebp;
                ecx = self.m.r32(edi.wrapping_add(0x84));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = 0x1999; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x70000;
                eax = eax.wrapping_add(0x70000);
                fl_a = eax; fl_b = addo;
                esi = edi;
                let addo = 0x76;
                edx = edx.wrapping_add(0x76);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0xE0000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5205A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x5205A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x5205A1);
                pc = 0x5205A1;
                continue;
            }
            0x5205A1 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = 1;
                fl_a = self.m.r32(eax.wrapping_add(0x30)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x520602; continue; }
                pc = 0x5205AF;
                continue;
            }
            0x5205AF => {
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = self.m.r32(edi.wrapping_add(0x13C)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x520602; continue; }
                pc = 0x5205CD;
                continue;
            }
            0x5205CD => {
                fl_a = ebx; fl_b = 0x80000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x520602; continue; }
                pc = 0x5205D5;
                continue;
            }
            0x5205D5 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                self.m.w32(edi.wrapping_add(0x138), (ecx));
                { let v = 0x76; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                self.m.w32(edi.wrapping_add(0x98), (ebp));
                self.m.w32(edi.wrapping_add(0x90), (ebp));
                self.m.w32(edi.wrapping_add(0x94), (ebp));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5205F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5205F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x5205F8);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x520602 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x30000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52066B; continue; }
                pc = 0x52060C;
                continue;
            }
            0x52060C => {
                fl_a = self.m.r32(edi.wrapping_add(0x110)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x52066B; continue; }
                pc = 0x520614;
                continue;
            }
            0x520614 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                eax = (ecx & 0xFF);
                ecx = 6;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x52063F)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = self.m.r32(edi.wrapping_add(0xFC));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = self.m.r32(edi.wrapping_add(0x2C));
                edx = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x7780));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520661);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5216d0(&mut r) { self.gen_bt.push(0x520661); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x520661);
                self.m.w32(edi.wrapping_add(0x110), (0xC));
                pc = 0x52066B;
                continue;
            }
            0x52066B => {
                ebx = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52067C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x52067C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x52067C);
                ecx = self.m.r32(edi.wrapping_add(0x44));
                fl_a = ecx; fl_b = 0x7F;
                esi = self.m.r32(edi.wrapping_add(0x90));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5206C3; continue; }
                pc = 0x52068A;
                continue;
            }
            0x52068A => {
                fl_a = ecx; fl_b = 0x81;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52069A; continue; }
                pc = 0x520692;
                continue;
            }
            0x520692 => {
                fl_a = ecx; fl_b = 0x89;
                if fl_a != fl_b { pc = 0x5206C3; continue; }
                pc = 0x52069A;
                continue;
            }
            0x52069A => {
                fl_a = ebx; fl_b = 1;
                if fl_a == fl_b { pc = 0x5206C3; continue; }
                pc = 0x52069F;
                continue;
            }
            0x52069F => {
                eax = esi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x50000;
                edx = (edx & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                let addo = 0x7F;
                edx = edx.wrapping_add(0x7F);
                fl_a = edx; fl_b = addo;
                eax = edx;
                fl_a = ecx; fl_b = eax;
                if fl_a == fl_b { pc = 0x5206C3; continue; }
                pc = 0x5206B9;
                continue;
            }
            0x5206B9 => {
                edx = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5206C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5206C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5203D0, 0x5206C3);
                pc = 0x5206C3;
                continue;
            }
            0x5206C3 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                edx = eax;
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(0x114));
                edx = edx.wrapping_sub(self.m.r32(edi.wrapping_add(0x114)));
                fl_a = edx; fl_b = 0xA;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52070F; continue; }
                pc = 0x5206D9;
                continue;
            }
            0x5206D9 => {
                fl_a = esi; fl_b = 0xFFFF999A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5206F1; continue; }
                pc = 0x5206E1;
                continue;
            }
            0x5206E1 => {
                self.m.w32(edi.wrapping_add(0x114), (eax));
                self.m.w32(edi.wrapping_add(0x118), (0xFFFFFFFF));
                pc = 0x5206F1;
                continue;
            }
            0x5206F1 => {
                fl_a = esi; fl_b = 0x6666;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52070F; continue; }
                pc = 0x5206F9;
                continue;
            }
            0x5206F9 => {
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                self.m.w32(edi.wrapping_add(0x114), (eax));
                self.m.w32(edi.wrapping_add(0x118), (1));
                pc = 0x52070F;
                continue;
            }
            0x52070F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x520740 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520740(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520740, 0);
        let mut pc = 0x520740u32;
        loop {
            match pc {
            0x520740 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = self.m.r32(edi.wrapping_add(0x150));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0xC));
                esi = self.m.r32(edi.wrapping_add(0x44));
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x14);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520763);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520763); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520763);
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebp; fl_b = 0x76;
                if fl_a == fl_b { pc = 0x520774; continue; }
                pc = 0x52076E;
                continue;
            }
            0x52076E => {
                self.m.w32(edi.wrapping_add(0x138), (ebx));
                pc = 0x520774;
                continue;
            }
            0x520774 => {
                eax = ebp.wrapping_sub(0x65);
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x520A2C; continue; }
                pc = 0x520780;
                continue;
            }
            0x520780 => {
                ecx = (self.m.r8(eax.wrapping_add(0x520A64)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x520A3C));
                continue;
            }
            0x52078E => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52079B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52079B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x52079B);
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x95; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5207AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5207AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5207AD);
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5207BA => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5207C7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5207C7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5207C7);
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x94; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5207D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5207D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5207D9);
                self.m.w32(edi.wrapping_add(0x8C), (ebx));
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5207EC => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5207F9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5207F9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5207F9);
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x201; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52080B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52080B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x52080B);
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x520818 => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520825);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520825); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520825);
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1FE; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520837);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520837); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520837);
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x520844 => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520851);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520851); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520851);
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0x180;
                eax = self.m.r32(edi.wrapping_add(0x94));
                if fl_a != fl_b { pc = 0x520868; continue; }
                pc = 0x520861;
                continue;
            }
            0x520861 => {
                { let v = 0x181; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x520880;
                continue;
            }
            0x520868 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x60000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52087B; continue; }
                pc = 0x520874;
                continue;
            }
            0x520874 => {
                { let v = 0x110; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x520880;
                continue;
            }
            0x52087B => {
                { let v = 0x113; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x520880;
                continue;
            }
            0x520880 => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52088D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52088D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x52088D);
                self.m.w32(edi.wrapping_add(0x10C), (1));
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5208A4 => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5208B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5208B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5208B1);
                fl_a = self.m.r32(edi.wrapping_add(0x138)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x520901; continue; }
                pc = 0x5208B9;
                continue;
            }
            0x5208B9 => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x124; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5208CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5208CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5208CB);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5208D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x5208D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5208D3);
                edx = 0;
                fl_a = 0; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                ecx = 6;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x5208DF)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = 8;
                edx = edx.wrapping_add(8);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5208EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5216d0(&mut r) { self.gen_bt.push(0x5208EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5208EA);
                self.m.w32(edi.wrapping_add(0x10C), (1));
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x520901 => {
                fl_a = esi; fl_b = 0x7F;
                if fl_a != fl_b { pc = 0x520942; continue; }
                pc = 0x520906;
                continue;
            }
            0x520906 => {
                fl_a = self.m.r32(edi.wrapping_add(0x140)); fl_b = 0x80000;
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52093B; continue; }
                pc = 0x52091D;
                continue;
            }
            0x52091D => {
                { let v = 0x12A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520924);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520924); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520924);
                self.m.w32(edi.wrapping_add(0x10C), (1));
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52093B => {
                { let v = 0x127; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520942);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520942); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520942);
                pc = 0x520942;
                continue;
            }
            0x520942 => {
                self.m.w32(edi.wrapping_add(0x10C), (1));
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x520959 => {
                fl_a = esi; fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x520A2C; continue; }
                pc = 0x520965;
                continue;
            }
            0x520965 => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52096C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_520a90(&mut r) { self.gen_bt.push(0x52096C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x52096C);
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x520979 => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520986);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520986); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520986);
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x280; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520998);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520998); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520998);
                edx = 9;
                ecx = edi;
                self.m.w32(edi.wrapping_add(0x34), (0x400000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5209AB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d80(&mut r) { self.gen_bt.push(0x5209AB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5209AB);
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5209B8 => {
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x14));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5209C5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5209C5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5209C5);
                ecx = self.m.r32(edi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0x1C));
                { let v = 0x1FA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5209D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5209D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5209D7);
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5209DF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x5209DF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x5209DF);
                ecx = self.m.r32(edi.wrapping_add(0xFC));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                fl_a = eax & 0x10000; fl_b = 0;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x520A00; continue; }
                pc = 0x5209F7;
                continue;
            }
            0x5209F7 => {
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x770C));
                pc = 0x520A07;
                continue;
            }
            0x520A00 => {
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7778));
                pc = 0x520A07;
                continue;
            }
            0x520A07 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520A14);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x520A14); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520740, 0x520A14);
                self.m.w32(edi.wrapping_add(0x120), (ebx));
                self.m.w32(edi.wrapping_add(0x90), (ebx));
                self.m.w32(edi.wrapping_add(0x94), (ebx));
                self.m.w32(edi.wrapping_add(0x98), (ebx));
                pc = 0x520A2C;
                continue;
            }
            0x520A2C => {
                self.m.w32(edi.wrapping_add(0x44), (ebp));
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x520a90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520a90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520A90, 0);
        let mut pc = 0x520A90u32;
        loop {
            match pc {
            0x520A90 => {
                ecx = self.m.r32(esi.wrapping_add(0x150));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x138), (eax));
                self.m.w32(esi.wrapping_add(0x10C), (1));
                self.m.w32(esi.wrapping_add(0x13C), (eax));
                self.m.w32(esi.wrapping_add(0x140), (eax));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x14));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520ABB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520ABB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520A90, 0x520ABB);
                ecx = self.m.r32(esi.wrapping_add(0x150));
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax.wrapping_add(0x1C));
                { let v = 0xB9; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520ACD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520ACD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520A90, 0x520ACD);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x520ad0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520ad0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520AD0, 0);
        let mut pc = 0x520AD0u32;
        loop {
            match pc {
            0x520AD0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = esp.wrapping_add(8);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x18);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x18);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520AEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_520f10(&mut r) { self.gen_bt.push(0x520AEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520AD0, 0x520AEF);
                eax = self.m.r32(esi.wrapping_add(0x104));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) >= 0 { pc = 0x520B13; continue; }
                pc = 0x520AFE;
                continue;
            }
            0x520AFE => {
                eax = self.m.r32(ecx.wrapping_add(0x3608));
                fl_a = eax; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x520B1A; continue; }
                pc = 0x520B0B;
                continue;
            }
            0x520B0B => {
                eax = self.m.r32(ecx.wrapping_add(0x3604));
                pc = 0x520B1A;
                continue;
            }
            0x520B13 => {
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x520B1A;
                continue;
            }
            0x520B1A => {
                edx = self.m.r32(esp);
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = eax.wrapping_mul(4).wrapping_add(0xD0000);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520B3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x520B3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520AD0, 0x520B3F);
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

    /// WA 0x520b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520B50, 0);
        let mut pc = 0x520B50u32;
        loop {
            match pc {
            0x520B50 => {
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = edi; fl_b = 2;
                esi = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x520CE2; continue; }
                pc = 0x520B64;
                continue;
            }
            0x520B64 => {
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x28));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x28)));
                ecx = self.m.r32(esp.wrapping_add(0x24));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x2C)));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(edx.wrapping_add(0x5C4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520B8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520B8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520B50, 0x520B8C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x520CE2; continue; }
                pc = 0x520B94;
                continue;
            }
            0x520B94 => {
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
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebx = ecx;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                fl_a = ebx; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ebp = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x20000);
                if (fl_a as i32) > (fl_b as i32) { pc = 0x520CE2; continue; }
                pc = 0x520BCE;
                continue;
            }
            0x520BCE => {
                pc = 0x520BD0;
                continue;
            }
            0x520BD0 => {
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
                edx = self.m.r32(edx.wrapping_add(0x22C));
                edi = edi.wrapping_mul(0x19660D);
                self.m.w32(esp.wrapping_add(0x28), (edx));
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
                edx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xCCC);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x45DC)); fl_b = edx;
                eax = self.m.r32(esp.wrapping_add(0x2C));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x2C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x2C)));
                fl_a = edi; fl_b = addo;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                let addo = 0x76;
                edx = edx.wrapping_add(0x76);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = ebx;
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x24)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi.wrapping_add(edx.wrapping_mul(2)).wrapping_sub(0x8000);
                edx = ebx;
                edx = edx.wrapping_mul(self.m.r32(esp.wrapping_add(0x2C)));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x8000);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                let addo = self.m.r32(esp.wrapping_add(0x3C));
                ecx = ecx.wrapping_add(self.m.r32(esp.wrapping_add(0x3C)));
                fl_a = ecx; fl_b = addo;
                eax = 0x80000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520CD5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x520CD5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520B50, 0x520CD5);
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(esp.wrapping_add(0x2C));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x520BD0; continue; }
                pc = 0x520CE2;
                continue;
            }
            0x520CE2 => {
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x520cf0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520cf0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520CF0, 0);
        let mut pc = 0x520CF0u32;
        loop {
            match pc {
            0x520CF0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0xC;
                esp = esp.wrapping_sub(0xC);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = ebx.wrapping_sub(2);
                fl_a = eax; fl_b = 0x56;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                if fl_a > fl_b { pc = 0x520E80; continue; }
                pc = 0x520D21;
                continue;
            }
            0x520D21 => {
                edx = (self.m.r8(eax.wrapping_add(0x520EB4)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x520EA0));
                continue;
            }
            0x520D2F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520D37);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x520D37); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520D37);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520D3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_520ad0(&mut r) { self.gen_bt.push(0x520D3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520D3E);
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520D45);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x520D45); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520D45);
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520D59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x520D59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520D59);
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
            0x520D62 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520D76);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x520D76); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520D76);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520D7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5217e0(&mut r) { self.gen_bt.push(0x520D7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520D7C);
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
            0x520D85 => {
                eax = self.m.r32(esi.wrapping_add(0x104));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520D99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x520D99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520D99);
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
            0x520DA2 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x85;
                if fl_a == fl_b { pc = 0x520E94; continue; }
                pc = 0x520DB0;
                continue;
            }
            0x520DB0 => {
                fl_a = eax; fl_b = 0x82;
                if fl_a == fl_b { pc = 0x520E94; continue; }
                pc = 0x520DBB;
                continue;
            }
            0x520DBB => {
                edi = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520DCF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x520DCF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520DCF);
                eax = self.m.r32(esi.wrapping_add(0xD4));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0xD4), (0));
                if fl_a == 0 { pc = 0x520E94; continue; }
                pc = 0x520DE7;
                continue;
            }
            0x520DE7 => {
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x520DF8; continue; }
                pc = 0x520DF0;
                continue;
            }
            0x520DF0 => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                pc = 0x520DF8;
                continue;
            }
            0x520DF8 => {
                ecx = self.m.r32(edi.wrapping_add(8));
                edx = self.m.r32(edi.wrapping_add(4));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520E11);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_520b50(&mut r) { self.gen_bt.push(0x520E11); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520E11);
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x520E94; continue; }
                pc = 0x520E1A;
                continue;
            }
            0x520E1A => {
                eax = self.m.r32(esi.wrapping_add(0x94));
                edi = self.m.r32(esi.wrapping_add(0x90));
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
                edx = self.m.r32(esi);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = self.m.r32(edx.wrapping_add(0x38));
                fl_a = ecx; fl_b = 0x70000;
                ecx = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x520E4C; continue; }
                pc = 0x520E45;
                continue;
            }
            0x520E45 => {
                { let v = 0x81; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x520E51;
                continue;
            }
            0x520E4C => {
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x520E51;
                continue;
            }
            0x520E51 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520E53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520E53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520E53);
                fl_a = edi; fl_b = 0xFFFF999A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x520E65; continue; }
                pc = 0x520E5B;
                continue;
            }
            0x520E5B => {
                self.m.w32(esi.wrapping_add(0x118), (0xFFFFFFFF));
                pc = 0x520E65;
                continue;
            }
            0x520E65 => {
                fl_a = edi; fl_b = 0x6666;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x520E94; continue; }
                pc = 0x520E6D;
                continue;
            }
            0x520E6D => {
                self.m.w32(esi.wrapping_add(0x118), (1));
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
            0x520E80 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0x10));
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520E94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x520E94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520CF0, 0x520E94);
                pc = 0x520E94;
                continue;
            }
            0x520E94 => {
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

    /// WA 0x520f10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_520f10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x520F10, 0);
        let mut pc = 0x520F10u32;
        loop {
            match pc {
            0x520F10 => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(ebp, (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                self.m.w32(ebx, (ecx));
                ecx = self.m.r32(esi.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x520F3E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x520F3E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x520F10, 0x520F3E);
                ecx = self.m.r32(edi);
                eax = ecx;
                fl_a = eax; fl_b = 0x18A;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x520F65; continue; }
                pc = 0x520F49;
                continue;
            }
            0x520F49 => {
                if fl_a == fl_b { pc = 0x520FA2; continue; }
                pc = 0x520F4B;
                continue;
            }
            0x520F4B => {
                fl_a = eax; fl_b = 0x89;
                eax = eax.wrapping_sub(0x89);
                fl_a = eax; fl_b = 0xFE;
                if fl_a > fl_b { pc = 0x520FBC; continue; }
                pc = 0x520F57;
                continue;
            }
            0x520F57 => {
                eax = (self.m.r8(eax.wrapping_add(0x521014)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x52100C));
                continue;
            }
            0x520F65 => {
                fl_a = eax; fl_b = 0x80012D;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x520F88; continue; }
                pc = 0x520F6C;
                continue;
            }
            0x520F6C => {
                if fl_a == fl_b { pc = 0x520FA2; continue; }
                pc = 0x520F6E;
                continue;
            }
            0x520F6E => {
                fl_a = eax; fl_b = 0x18D;
                eax = eax.wrapping_sub(0x18D);
                fl_a = eax; fl_b = 0xC2;
                if fl_a > fl_b { pc = 0x520FBC; continue; }
                pc = 0x520F7A;
                continue;
            }
            0x520F7A => {
                edx = (self.m.r8(eax.wrapping_add(0x52111C)) as u32);
                pc = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x521114));
                continue;
            }
            0x520F88 => {
                fl_a = eax; fl_b = 0x800130;
                eax = eax.wrapping_sub(0x800130);
                fl_a = eax; fl_b = 0xC7;
                if fl_a > fl_b { pc = 0x520FBC; continue; }
                pc = 0x520F94;
                continue;
            }
            0x520F94 => {
                eax = (self.m.r8(eax.wrapping_add(0x5211E8)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5211E0));
                continue;
            }
            0x520FA2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x11C)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x520FB7; continue; }
                pc = 0x520FAB;
                continue;
            }
            0x520FAB => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edi, (ecx));
                fl_a = self.m.r32(esi.wrapping_add(0x11C)); fl_b = 0;
                pc = 0x520FB7;
                continue;
            }
            0x520FB7 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x520FBC; continue; }
                pc = 0x520FB9;
                continue;
            }
            0x520FB9 => {
                let addo = 2;
                { let v = (self.m.r32(edi).wrapping_add(2)); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = addo;
                pc = 0x520FBC;
                continue;
            }
            0x520FBC => {
                fl_a = self.m.r32(edi); fl_b = 0x95;
                if fl_a != fl_b { pc = 0x520FF7; continue; }
                pc = 0x520FC4;
                continue;
            }
            0x520FC4 => {
                ecx = self.m.r32(ebp);
                let addo = self.m.r32(ebx);
                ecx = ecx.wrapping_add(self.m.r32(ebx));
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
                if (fl_a as i32) < (fl_b as i32) { pc = 0x520FF0; continue; }
                pc = 0x520FE7;
                continue;
            }
            0x520FE7 => {
                edx = 4;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = edx;
                pc = 0x520FF0;
                continue;
            }
            0x520FF0 => {
                let addo = 0x95;
                eax = eax.wrapping_add(0x95);
                fl_a = eax; fl_b = addo;
                self.m.w32(edi, (eax));
                pc = 0x520FF7;
                continue;
            }
            0x520FF7 => {
                fl_a = self.m.r32(esi.wrapping_add(0x118)); fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521008; continue; }
                pc = 0x521002;
                continue;
            }
            0x521002 => {
                { let v = (self.m.r32(edi) ^ 0x40000); self.m.w32(edi, v); }
                fl_a = self.m.r32(edi); fl_b = 0;
                pc = 0x521008;
                continue;
            }
            0x521008 => {
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5212b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5212b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5212B0, 0);
        let mut pc = 0x5212B0u32;
        loop {
            match pc {
            0x5212B0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0xFC));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x84));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x1E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0xA0000;
                ecx = ecx.wrapping_add(0xA0000);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5212D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x5212D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5212B0, 0x5212D7);
                eax = self.m.r32(esi.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5212F2; continue; }
                pc = 0x5212EC;
                continue;
            }
            0x5212EC => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x5212F2;
                continue;
            }
            0x5212F2 => {
                esi = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(esi.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521303; continue; }
                pc = 0x5212FD;
                continue;
            }
            0x5212FD => {
                self.m.w32(esi.wrapping_add(0x7E48), (edx));
                pc = 0x521303;
                continue;
            }
            0x521303 => {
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

    /// WA 0x521310 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_521310(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x521310, 0);
        let mut pc = 0x521310u32;
        loop {
            match pc {
            0x521310 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x130));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x12C)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x12C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x12C)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x12C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x84));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = 0x10000;
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5213F1; continue; }
                pc = 0x521350;
                continue;
            }
            0x521350 => {
                let addo = 0x80000;
                ecx = ecx.wrapping_add(0x80000);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x52135A;
                continue;
            }
            0x52135A => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x12C)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x12C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x12C)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x10), (0xDFFFF));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (0x84));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x34), (edx));
                self.m.w32(esp.wrapping_add(0x38), (0xA3D));
                eax = self.m.r32(ecx.wrapping_add(0x68));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5213E5; continue; }
                pc = 0x5213AA;
                continue;
            }
            0x5213AA => {
                pc = 0x5213B0;
                continue;
            }
            0x5213B0 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0x1A;
                if fl_a != fl_b { pc = 0x5213BB; continue; }
                pc = 0x5213B6;
                continue;
            }
            0x5213B6 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5213C3; continue; }
                pc = 0x5213BB;
                continue;
            }
            0x5213BB => {
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5213B0; continue; }
                pc = 0x5213C1;
                continue;
            }
            0x5213C1 => {
                pc = 0x5213E5;
                continue;
            }
            0x5213C3 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5213E5; continue; }
                pc = 0x5213CA;
                continue;
            }
            0x5213CA => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5213E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5213E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521310, 0x5213E0);
                edx = 0x10000;
                pc = 0x5213E5;
                continue;
            }
            0x5213E5 => {
                fl_a = self.m.r32(esi.wrapping_add(0x12C)); fl_b = edx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52135A; continue; }
                pc = 0x5213F1;
                continue;
            }
            0x5213F1 => {
                let addo = 0xFFFFF334;
                { let v = (self.m.r32(esi.wrapping_add(0x130)).wrapping_add(0xFFFFF334)); self.m.w32(esi.wrapping_add(0x130), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x130)); fl_b = addo;
                if (fl_a as i32) >= 0 { pc = 0x521403; continue; }
                pc = 0x5213FD;
                continue;
            }
            0x5213FD => {
                self.m.w32(esi.wrapping_add(0x130), (edi));
                pc = 0x521403;
                continue;
            }
            0x521403 => {
                edi = self.m.r32(esp);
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

    /// WA 0x521410 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_521410(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x521410, 0);
        let mut pc = 0x521410u32;
        loop {
            match pc {
            0x521410 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                eax = self.m.r32(esi.wrapping_add(0x128));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x124)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x124), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x124)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x124));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esi.wrapping_add(0x84));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521500; continue; }
                pc = 0x521452;
                continue;
            }
            0x521452 => {
                let addo = 0x70000;
                ecx = ecx.wrapping_add(0x70000);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                pc = 0x52145C;
                continue;
            }
            0x52145C => {
                eax = self.m.r32(esp.wrapping_add(0xC));
                ecx = self.m.r32(esi.wrapping_add(0x128));
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x124)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x124), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x124)); fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x10), (0xE0000));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x20), (edi));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (0x1FB));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x38), (ecx));
                eax = self.m.r32(edx.wrapping_add(0x68));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5214F0; continue; }
                pc = 0x5214BF;
                continue;
            }
            0x5214BF => {
                pc = 0x5214C0;
                continue;
            }
            0x5214C0 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = 0x1A;
                if fl_a != fl_b { pc = 0x5214CB; continue; }
                pc = 0x5214C6;
                continue;
            }
            0x5214C6 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5214D3; continue; }
                pc = 0x5214CB;
                continue;
            }
            0x5214CB => {
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5214C0; continue; }
                pc = 0x5214D1;
                continue;
            }
            0x5214D1 => {
                pc = 0x5214F0;
                continue;
            }
            0x5214D3 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5214F0; continue; }
                pc = 0x5214DA;
                continue;
            }
            0x5214DA => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5214F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5214F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521410, 0x5214F0);
                pc = 0x5214F0;
                continue;
            }
            0x5214F0 => {
                fl_a = self.m.r32(esi.wrapping_add(0x124)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x52145C; continue; }
                pc = 0x521500;
                continue;
            }
            0x521500 => {
                eax = self.m.r32(esi.wrapping_add(0x128));
                fl_a = eax; fl_b = 0x1999;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x52151E; continue; }
                pc = 0x52150D;
                continue;
            }
            0x52150D => {
                let addo = 0xFFFFE667;
                eax = eax.wrapping_add(0xFFFFE667);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x128), (eax));
                edi = self.m.r32(esp);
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
            0x52151E => {
                self.m.w32(esi.wrapping_add(0x128), (edi));
                edi = self.m.r32(esp);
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

    /// WA 0x521530 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_521530(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x521530, 0);
        let mut pc = 0x521530u32;
        loop {
            match pc {
            0x521530 => {
                fl_a = esp; fl_b = 0x18;
                esp = esp.wrapping_sub(0x18);
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 0x85;
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp, (eax));
                if fl_a != fl_b { pc = 0x521602; continue; }
                pc = 0x52154F;
                continue;
            }
            0x52154F => {
                let addo = 0x4000;
                { let v = (self.m.r32(esi.wrapping_add(0x134)).wrapping_add(0x4000)); self.m.w32(esi.wrapping_add(0x134), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x134)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x134));
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521602; continue; }
                pc = 0x52156A;
                continue;
            }
            0x52156A => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = ecx.wrapping_sub(0x50000);
                pc = 0x521572;
                continue;
            }
            0x521572 => {
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(esi.wrapping_add(0x134)).wrapping_add(0xFFFF0000)); self.m.w32(esi.wrapping_add(0x134), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x134)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                edx = self.m.r32(esi.wrapping_add(0x118));
                ecx = self.m.r32(esp.wrapping_add(8));
                edx = edx.wrapping_mul(0x30000);
                edi = edx.wrapping_add(ecx.wrapping_mul(1));
                ecx = self.m.r32(esi.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0x60));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5215C5; continue; }
                pc = 0x5215B3;
                continue;
            }
            0x5215B3 => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0x18;
                if fl_a != fl_b { pc = 0x5215BF; continue; }
                pc = 0x5215B9;
                continue;
            }
            0x5215B9 => {
                fl_a = self.m.r32(ecx.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x521606; continue; }
                pc = 0x5215BF;
                continue;
            }
            0x5215BF => {
                ecx = self.m.r32(ecx);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x5215B3; continue; }
                pc = 0x5215C5;
                continue;
            }
            0x5215C5 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5215C7;
                continue;
            }
            0x5215C7 => {
                eax = eax & 3;
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (edi));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x20), (0));
                self.m.w32(esp.wrapping_add(0x24), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5215F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5471b0(&mut r) { self.gen_bt.push(0x5215F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521530, 0x5215F0);
                fl_a = self.m.r32(esi.wrapping_add(0x134)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x521572; continue; }
                pc = 0x521600;
                continue;
            }
            0x521600 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x521602;
                continue;
            }
            0x521602 => {
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x521606 => {
                ecx = self.m.r32(ecx.wrapping_add(0xC));
                pc = 0x5215C7;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x521610 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_521610(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x521610, 0);
        let mut pc = 0x521610u32;
        loop {
            match pc {
            0x521610 => {
                eax = self.m.r32(esi.wrapping_add(0x154));
                fl_a = eax & eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x521668; continue; }
                pc = 0x52161B;
                continue;
            }
            0x52161B => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521622);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546cd0(&mut r) { self.gen_bt.push(0x521622); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521610, 0x521622);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x521668; continue; }
                pc = 0x521626;
                continue;
            }
            0x521626 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x154));
                if fl_a == fl_b { pc = 0x52165E; continue; }
                pc = 0x521635;
                continue;
            }
            0x521635 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52165E; continue; }
                pc = 0x521639;
                continue;
            }
            0x521639 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x521651; continue; }
                pc = 0x521641;
                continue;
            }
            0x521641 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52164F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x52164F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521610, 0x52164F);
                pc = 0x52165E;
                continue;
            }
            0x521651 => {
                eax = self.m.r32(eax.wrapping_add(8));
                ebx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(ebx.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52165E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52165E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521610, 0x52165E);
                pc = 0x52165E;
                continue;
            }
            0x52165E => {
                self.m.w32(esi.wrapping_add(0x154), (0));
                pc = 0x521668;
                continue;
            }
            0x521668 => {
                eax = self.m.r32(esi.wrapping_add(0x158));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5216C9; continue; }
                pc = 0x521672;
                continue;
            }
            0x521672 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521679);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546cd0(&mut r) { self.gen_bt.push(0x521679); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521610, 0x521679);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5216C9; continue; }
                pc = 0x52167D;
                continue;
            }
            0x52167D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x158));
                if fl_a == fl_b { pc = 0x5216BF; continue; }
                pc = 0x52168C;
                continue;
            }
            0x52168C => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5216BF; continue; }
                pc = 0x521690;
                continue;
            }
            0x521690 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5216B2; continue; }
                pc = 0x521698;
                continue;
            }
            0x521698 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5216A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x5216A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521610, 0x5216A6);
                self.m.w32(esi.wrapping_add(0x158), (0));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5216B2 => {
                eax = self.m.r32(eax.wrapping_add(8));
                ebx = self.m.r32(eax);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x28));
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5216BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5216BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521610, 0x5216BF);
                pc = 0x5216BF;
                continue;
            }
            0x5216BF => {
                self.m.w32(esi.wrapping_add(0x158), (0));
                pc = 0x5216C9;
                continue;
            }
            0x5216C9 => {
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

    /// WA 0x5216d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5216d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5216D0, 0);
        let mut pc = 0x5216D0u32;
        loop {
            match pc {
            0x5216D0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(0x158));
                fl_a = edx & edx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x52170E; continue; }
                pc = 0x5216DC;
                continue;
            }
            0x5216DC => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52170E; continue; }
                pc = 0x5216E5;
                continue;
            }
            0x5216E5 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x52170E; continue; }
                pc = 0x5216E9;
                continue;
            }
            0x5216E9 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x521701; continue; }
                pc = 0x5216F1;
                continue;
            }
            0x5216F1 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5216FF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x5216FF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5216D0, 0x5216FF);
                pc = 0x52170E;
                continue;
            }
            0x521701 => {
                eax = self.m.r32(eax.wrapping_add(8));
                esi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(esi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52170E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52170E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5216D0, 0x52170E);
                pc = 0x52170E;
                continue;
            }
            0x52170E => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521727);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x521727); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5216D0, 0x521727);
                self.m.w32(edi.wrapping_add(0x158), (eax));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x521740 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_521740(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x521740, 0);
        let mut pc = 0x521740u32;
        loop {
            match pc {
            0x521740 => {
                edx = self.m.r32(esi.wrapping_add(0x158));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = edi;
                if fl_a == fl_b { pc = 0x521782; continue; }
                pc = 0x52174D;
                continue;
            }
            0x52174D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x521782; continue; }
                pc = 0x521755;
                continue;
            }
            0x521755 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521782; continue; }
                pc = 0x521759;
                continue;
            }
            0x521759 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x521777; continue; }
                pc = 0x521761;
                continue;
            }
            0x521761 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52176F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x52176F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521740, 0x52176F);
                self.m.w32(esi.wrapping_add(0x158), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x521777 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521782);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x521782); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521740, 0x521782);
                pc = 0x521782;
                continue;
            }
            0x521782 => {
                self.m.w32(esi.wrapping_add(0x158), (edi));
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

    /// WA 0x521790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_521790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x521790, 0);
        let mut pc = 0x521790u32;
        loop {
            match pc {
            0x521790 => {
                edx = self.m.r32(esi.wrapping_add(0x154));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = edi;
                if fl_a == fl_b { pc = 0x5217D2; continue; }
                pc = 0x52179D;
                continue;
            }
            0x52179D => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5217D2; continue; }
                pc = 0x5217A5;
                continue;
            }
            0x5217A5 => {
                fl_a = edx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5217D2; continue; }
                pc = 0x5217A9;
                continue;
            }
            0x5217A9 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5217C7; continue; }
                pc = 0x5217B1;
                continue;
            }
            0x5217B1 => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5217BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x5217BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521790, 0x5217BF);
                self.m.w32(esi.wrapping_add(0x154), (edi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5217C7 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                eax = self.m.r32(ecx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x28));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5217D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5217D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521790, 0x5217D2);
                pc = 0x5217D2;
                continue;
            }
            0x5217D2 => {
                self.m.w32(esi.wrapping_add(0x154), (edi));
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

    /// WA 0x5217e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5217e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5217E0, 0);
        let mut pc = 0x5217E0u32;
        loop {
            match pc {
            0x5217E0 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ebx.wrapping_add(0x94));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = ebp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if fl_a != fl_b { pc = 0x52181B; continue; }
                pc = 0x521805;
                continue;
            }
            0x521805 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x52181B; continue; }
                pc = 0x52180D;
                continue;
            }
            0x52180D => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521814);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_521410(&mut r) { self.gen_bt.push(0x521814); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521814);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521819);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_521310(&mut r) { self.gen_bt.push(0x521819); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521819);
                pc = 0x521827;
                continue;
            }
            0x52181B => {
                self.m.w32(ebx.wrapping_add(0x124), (ebp));
                self.m.w32(ebx.wrapping_add(0x12C), (ebp));
                pc = 0x521827;
                continue;
            }
            0x521827 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52182E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_521530(&mut r) { self.gen_bt.push(0x52182E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x52182E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521833);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_521610(&mut r) { self.gen_bt.push(0x521833); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521833);
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                edx = self.m.r32(ebx.wrapping_add(0xFC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521848);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501340(&mut r) { self.gen_bt.push(0x521848); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521848);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x521878; continue; }
                pc = 0x52184C;
                continue;
            }
            0x52184C => {
                esi = 0x1B2;
                pc = 0x521851;
                continue;
            }
            0x521851 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521878; continue; }
                pc = 0x52185F;
                continue;
            }
            0x52185F => {
                edx = self.m.r32(ebx.wrapping_add(0x100));
                eax = self.m.r32(ebx.wrapping_add(0xFC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521874);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501340(&mut r) { self.gen_bt.push(0x521874); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521874);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x521851; continue; }
                pc = 0x521878;
                continue;
            }
            0x521878 => {
                ecx = self.m.r32(ebx.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(8));
                { let v = 0x51E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52188A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52188A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x52188A);
                eax = self.m.r32(ebx.wrapping_add(0x110));
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x52189D; continue; }
                pc = 0x521894;
                continue;
            }
            0x521894 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x110), (eax));
                pc = 0x52189D;
                continue;
            }
            0x52189D => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                fl_a = edi; fl_b = self.m.r32(ecx.wrapping_add(0x5E4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x521CBF; continue; }
                pc = 0x5218AF;
                continue;
            }
            0x5218AF => {
                fl_a = self.m.r32(ebx.wrapping_add(0x90)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x521908; continue; }
                pc = 0x5218B7;
                continue;
            }
            0x5218B7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x94)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x521908; continue; }
                pc = 0x5218BF;
                continue;
            }
            0x5218BF => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x521908; continue; }
                pc = 0x5218C7;
                continue;
            }
            0x5218C7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB4)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x521908; continue; }
                pc = 0x5218CF;
                continue;
            }
            0x5218CF => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB8)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x521908; continue; }
                pc = 0x5218D7;
                continue;
            }
            0x5218D7 => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x65;
                if fl_a == fl_b { pc = 0x5218E6; continue; }
                pc = 0x5218DF;
                continue;
            }
            0x5218DF => {
                fl_a = eax; fl_b = 0x8B;
                if fl_a != fl_b { pc = 0x521908; continue; }
                pc = 0x5218E6;
                continue;
            }
            0x5218E6 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x82; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5218F4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5218F4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x5218F4);
                ecx = self.m.r32(ebx.wrapping_add(0x104));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521908);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x521908); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521908);
                pc = 0x521908;
                continue;
            }
            0x521908 => {
                ecx = self.m.r32(ebx.wrapping_add(0x150));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x24);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52191F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52191F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x52191F);
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x52193E; continue; }
                pc = 0x521927;
                continue;
            }
            0x521927 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = 0x85;
                if fl_a == fl_b { pc = 0x52193E; continue; }
                pc = 0x521930;
                continue;
            }
            0x521930 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x85; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52193E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52193E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x52193E);
                pc = 0x52193E;
                continue;
            }
            0x52193E => {
                eax = self.m.r32(ebx.wrapping_add(0x44));
                fl_a = eax; fl_b = 0x82;
                if fl_a == fl_b { pc = 0x521C15; continue; }
                pc = 0x52194C;
                continue;
            }
            0x52194C => {
                let addo = 0xFFFFFF82;
                eax = eax.wrapping_add(0xFFFFFF82);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x52196C; continue; }
                pc = 0x521954;
                continue;
            }
            0x521954 => {
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = 0x80000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52196C; continue; }
                pc = 0x52195E;
                continue;
            }
            0x52195E => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x80; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52196C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52196C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x52196C);
                pc = 0x52196C;
                continue;
            }
            0x52196C => {
                eax = self.m.r32(ebx.wrapping_add(0x84));
                edx = self.m.r32(ebx.wrapping_add(0x8C));
                ebp = self.m.r32(ebx.wrapping_add(0x88));
                esi = self.m.r32(ebx.wrapping_add(0x90));
                edi = self.m.r32(ebx.wrapping_add(0x94));
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x44));
                let addo = 0xFFFFFF9B;
                eax = eax.wrapping_add(0xFFFFFF9B);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x26;
                if fl_a > fl_b { pc = 0x521AA6; continue; }
                pc = 0x52199D;
                continue;
            }
            0x52199D => {
                ecx = (self.m.r8(eax.wrapping_add(0x521CF4)) as u32);
                pc = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x521CD8));
                continue;
            }
            0x5219AB => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521AA6; continue; }
                pc = 0x5219B9;
                continue;
            }
            0x5219B9 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                pc = 0x521AA4;
                continue;
            }
            0x5219C7 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5219CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x5219CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x5219CE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x521AA6; continue; }
                pc = 0x5219D6;
                continue;
            }
            0x5219D6 => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 0x76; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                pc = 0x521AA4;
                continue;
            }
            0x5219E4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x138)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5219AB; continue; }
                pc = 0x5219ED;
                continue;
            }
            0x5219ED => {
                fl_a = self.m.r32(esp.wrapping_add(0x24)); fl_b = 0xAC68;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5219AB; continue; }
                pc = 0x5219F7;
                continue;
            }
            0x5219F7 => {
                { let v = 0x36; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521A00);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5216d0(&mut r) { self.gen_bt.push(0x521A00); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521A00);
                self.m.w32(ebx.wrapping_add(0x138), (0));
                pc = 0x5219AB;
                continue;
            }
            0x521A0C => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x94;
                if fl_a != fl_b { pc = 0x521AA6; continue; }
                pc = 0x521A1A;
                continue;
            }
            0x521A1A => {
                ecx = self.m.r32(ebx.wrapping_add(0x150));
                eax = self.m.r32(ecx);
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_mul(self.m.r32(ebx.wrapping_add(0x118)));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax.wrapping_add(0x10));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521A35);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x521A35); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521A35);
                pc = 0x521AA6;
                continue;
            }
            0x521A37 => {
                fl_a = esi; fl_b = 0xFFFF999A;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x521A49; continue; }
                pc = 0x521A3F;
                continue;
            }
            0x521A3F => {
                self.m.w32(ebx.wrapping_add(0x118), (0xFFFFFFFF));
                pc = 0x521A49;
                continue;
            }
            0x521A49 => {
                fl_a = esi; fl_b = 0x6666;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521A5B; continue; }
                pc = 0x521A51;
                continue;
            }
            0x521A51 => {
                self.m.w32(ebx.wrapping_add(0x118), (1));
                pc = 0x521A5B;
                continue;
            }
            0x521A5B => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x95;
                if fl_a != fl_b { pc = 0x521AA6; continue; }
                pc = 0x521A65;
                continue;
            }
            0x521A65 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x521A6D; continue; }
                pc = 0x521A69;
                continue;
            }
            0x521A69 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x521AA6; continue; }
                pc = 0x521A6D;
                continue;
            }
            0x521A6D => {
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521A74);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x521A74); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521A74);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521A86; continue; }
                pc = 0x521A7D;
                continue;
            }
            0x521A7D => {
                ecx = 0x20000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = ecx;
                pc = 0x521A86;
                continue;
            }
            0x521A86 => {
                ecx = self.m.r32(ebx.wrapping_add(0x150));
                edx = 0xFFFF;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edx.wrapping_add(0x10));
                pc = 0x521AA4;
                continue;
            }
            0x521AA4 => {
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521AA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x521AA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521AA6);
                pc = 0x521AA6;
                continue;
            }
            0x521AA6 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x10C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x521AEE; continue; }
                pc = 0x521AAF;
                continue;
            }
            0x521AAF => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521AB6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x521AB6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521AB6);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x521AEE; continue; }
                pc = 0x521ABA;
                continue;
            }
            0x521ABA => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                ecx = esp.wrapping_add(0x18);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521ACE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500230(&mut r) { self.gen_bt.push(0x521ACE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521ACE);
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x521AE6; continue; }
                pc = 0x521AD4;
                continue;
            }
            0x521AD4 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x108), (edx));
                self.m.w32(ebx.wrapping_add(0x10C), (ebp));
                pc = 0x521AF4;
                continue;
            }
            0x521AE6 => {
                self.m.w32(ebx.wrapping_add(0x108), (ebp));
                pc = 0x521AF4;
                continue;
            }
            0x521AEE => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                ebp = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x521AF4;
                continue;
            }
            0x521AF4 => {
                eax = self.m.r32(ebx.wrapping_add(0x118));
                ecx = self.m.r32(ebx.wrapping_add(0x11C));
                eax = eax.wrapping_mul(self.m.r32(ebx.wrapping_add(0x108)));
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x521B3F; continue; }
                pc = 0x521B0C;
                continue;
            }
            0x521B0C => {
                fl_a = ecx; fl_b = ebp;
                if fl_a == fl_b { pc = 0x521B1B; continue; }
                pc = 0x521B10;
                continue;
            }
            0x521B10 => {
                fl_a = ecx; fl_b = 1;
                if fl_a != fl_b { pc = 0x521B49; continue; }
                pc = 0x521B15;
                continue;
            }
            0x521B15 => {
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x521B49; continue; }
                pc = 0x521B19;
                continue;
            }
            0x521B19 => {
                pc = 0x521B43;
                continue;
            }
            0x521B1B => {
                fl_a = eax; fl_b = 0x547A;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521B2C; continue; }
                pc = 0x521B22;
                continue;
            }
            0x521B22 => {
                self.m.w32(ebx.wrapping_add(0x11C), (1));
                pc = 0x521B2C;
                continue;
            }
            0x521B2C => {
                fl_a = eax; fl_b = 0xFFFFAB86;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x521B49; continue; }
                pc = 0x521B33;
                continue;
            }
            0x521B33 => {
                self.m.w32(ebx.wrapping_add(0x11C), (0xFFFFFFFF));
                pc = 0x521B49;
                continue;
            }
            0x521B3F => {
                fl_a = eax; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521B49; continue; }
                pc = 0x521B43;
                continue;
            }
            0x521B43 => {
                self.m.w32(ebx.wrapping_add(0x11C), (ebp));
                pc = 0x521B49;
                continue;
            }
            0x521B49 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                fl_a = ecx; fl_b = 0x100000;
                ecx = ecx.wrapping_sub(0x100000);
                fl_a = esi; fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521B74; continue; }
                pc = 0x521B5C;
                continue;
            }
            0x521B5C => {
                edx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0x100000;
                edx = edx.wrapping_add(0x100000);
                fl_a = edx; fl_b = addo;
                fl_a = esi; fl_b = edx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x521B74; continue; }
                pc = 0x521B6C;
                continue;
            }
            0x521B6C => {
                self.m.w32(ebx.wrapping_add(0x148), (ebp));
                pc = 0x521BB4;
                continue;
            }
            0x521B74 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x148)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x521B97; continue; }
                pc = 0x521B7C;
                continue;
            }
            0x521B7C => {
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                ecx = ecx.wrapping_mul(0xF0);
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0x7774));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521B97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5216d0(&mut r) { self.gen_bt.push(0x521B97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521B97);
                pc = 0x521B97;
                continue;
            }
            0x521B97 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xBC)); fl_b = ebp;
                if fl_a == fl_b { pc = 0x521BAA; continue; }
                pc = 0x521B9F;
                continue;
            }
            0x521B9F => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521BAA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x521BAA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521BAA);
                pc = 0x521BAA;
                continue;
            }
            0x521BAA => {
                self.m.w32(ebx.wrapping_add(0x148), (1));
                pc = 0x521BB4;
                continue;
            }
            0x521BB4 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521BBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x521BBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521BBB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x521BD3; continue; }
                pc = 0x521BBF;
                continue;
            }
            0x521BBF => {
                eax = self.m.r32(ebx.wrapping_add(0x104));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521BD3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x521BD3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521BD3);
                pc = 0x521BD3;
                continue;
            }
            0x521BD3 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521BEE; continue; }
                pc = 0x521BE8;
                continue;
            }
            0x521BE8 => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x521BEE;
                continue;
            }
            0x521BEE => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521BFF; continue; }
                pc = 0x521BF9;
                continue;
            }
            0x521BF9 => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x521BFF;
                continue;
            }
            0x521BFF => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521C06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_520280(&mut r) { self.gen_bt.push(0x521C06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521C06);
                pc = 0x521C06;
                continue;
            }
            0x521C06 => {
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x521C15 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = 0xFFFFFFF4;
                fl_a = self.m.r32(eax.wrapping_add(0x5DC)); fl_b = ecx;
                edx = 0xC;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521C30; continue; }
                pc = 0x521C2A;
                continue;
            }
            0x521C2A => {
                self.m.w32(eax.wrapping_add(0x5DC), (edx));
                pc = 0x521C30;
                continue;
            }
            0x521C30 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7E48)); fl_b = ecx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521C41; continue; }
                pc = 0x521C3B;
                continue;
            }
            0x521C3B => {
                self.m.w32(eax.wrapping_add(0x7E48), (edx));
                pc = 0x521C41;
                continue;
            }
            0x521C41 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0x1FA;
                if fl_a != fl_b { pc = 0x521C06; continue; }
                pc = 0x521C4B;
                continue;
            }
            0x521C4B => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                fl_a = eax; fl_b = 0x8D79;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521CA8; continue; }
                pc = 0x521C56;
                continue;
            }
            0x521C56 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x120)); fl_b = ebp;
                if fl_a != fl_b { pc = 0x521CA8; continue; }
                pc = 0x521C5E;
                continue;
            }
            0x521C5E => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521C66);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x521C66); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521C66);
                ecx = self.m.r32(ebx.wrapping_add(0xFC));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0xF0);
                fl_a = eax & 0x10000; fl_b = 0;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                if fl_a == 0 { pc = 0x521C89; continue; }
                pc = 0x521C80;
                continue;
            }
            0x521C80 => {
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x770C));
                pc = 0x521C90;
                continue;
            }
            0x521C89 => {
                eax = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7778));
                pc = 0x521C90;
                continue;
            }
            0x521C90 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521C9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x521C9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521C9D);
                let addo = 1;
                { let v = (self.m.r32(ebx.wrapping_add(0x120)).wrapping_add(1)); self.m.w32(ebx.wrapping_add(0x120), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x120)); fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x521CA8;
                continue;
            }
            0x521CA8 => {
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521C06; continue; }
                pc = 0x521CB8;
                continue;
            }
            0x521CB8 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521CBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5212b0(&mut r) { self.gen_bt.push(0x521CBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521CBF);
                pc = 0x521CBF;
                continue;
            }
            0x521CBF => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521CCA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x521CCA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5217E0, 0x521CCA);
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
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x521d20 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_521d20(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x521D20, 0);
        let mut pc = 0x521D20u32;
        loop {
            match pc {
            0x521D20 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(8));
                fl_a = self.m.r32(ebp.wrapping_add(0x2C28)); fl_b = 0xFFFFFFFF;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x521E55; continue; }
                pc = 0x521D36;
                continue;
            }
            0x521D36 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x1EB0)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521D7F; continue; }
                pc = 0x521D41;
                continue;
            }
            0x521D41 => {
                edi = ebp.wrapping_add(0x518);
                pc = 0x521D47;
                continue;
            }
            0x521D47 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521D6E; continue; }
                pc = 0x521D4D;
                continue;
            }
            0x521D4D => {
                eax = edi.wrapping_sub(0x4F8);
                pc = 0x521D53;
                continue;
            }
            0x521D53 => {
                edx = self.m.r32(eax);
                fl_a = edx; fl_b = 0x82;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521D62; continue; }
                pc = 0x521D5D;
                continue;
            }
            0x521D5D => {
                let addo = 2;
                edx = edx.wrapping_add(2);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax, (edx));
                pc = 0x521D62;
                continue;
            }
            0x521D62 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521D53; continue; }
                pc = 0x521D6E;
                continue;
            }
            0x521D6E => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 0x51C;
                edi = edi.wrapping_add(0x51C);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_add(0x1EB0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521D47; continue; }
                pc = 0x521D7F;
                continue;
            }
            0x521D7F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x2C28)); fl_b = 0xFFFFFFFE;
                ecx = (ecx & !0xFF) | ((3) & 0xFF);
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xFFFEFD78;
                fl_a = eax; fl_b = 0;
                let addo = 0x526894;
                eax = eax.wrapping_add(0x526894);
                fl_a = eax; fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x521DB2; continue; }
                pc = 0x521DA0;
                continue;
            }
            0x521DA0 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                edi = self.m.r32(esi);
                self.m.w8(edx.wrapping_add(edi.wrapping_mul(1)), (0xFF) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x521DA0; continue; }
                pc = 0x521DB2;
                continue;
            }
            0x521DB2 => {
                edx = self.m.r32(esi.wrapping_add(0xC));
                edi = self.m.r32(esi);
                self.m.w32(edx.wrapping_add(edi.wrapping_mul(1)), (eax));
                let addo = 4;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(4)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                fl_a = (((ecx & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                self.m.w32(esi.wrapping_add(8), (eax));
                if fl_a == 0 { pc = 0x521DE2; continue; }
                pc = 0x521DC8;
                continue;
            }
            0x521DC8 => {
                pc = 0x521DD0;
                continue;
            }
            0x521DD0 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                edx = self.m.r32(esi);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), (0xFF) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                fl_a = (((self.m.r8(esi.wrapping_add(0xC)) as u32) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x521DD0; continue; }
                pc = 0x521DE2;
                continue;
            }
            0x521DE2 => {
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = self.m.r32(esi);
                eax = eax.wrapping_add(self.m.r32(esi));
                fl_a = eax; fl_b = addo;
                { let v = 0x2C10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521DF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x521DF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521D20, 0x521DF3);
                let addo = 0x2C10;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x2C10)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                edi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esi.wrapping_add(8), (eax));
                fl_a = self.m.r32(ebp.wrapping_add(0x1EB0)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521E8C; continue; }
                pc = 0x521E11;
                continue;
            }
            0x521E11 => {
                esi = ebp.wrapping_add(0x518);
                pc = 0x521E17;
                continue;
            }
            0x521E17 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521E3E; continue; }
                pc = 0x521E1D;
                continue;
            }
            0x521E1D => {
                eax = esi.wrapping_sub(0x4F8);
                pc = 0x521E23;
                continue;
            }
            0x521E23 => {
                edx = self.m.r32(eax);
                fl_a = edx; fl_b = 0x84;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521E32; continue; }
                pc = 0x521E2D;
                continue;
            }
            0x521E2D => {
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax, (edx));
                pc = 0x521E32;
                continue;
            }
            0x521E32 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521E23; continue; }
                pc = 0x521E3E;
                continue;
            }
            0x521E3E => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebp.wrapping_add(0x1EB0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521E17; continue; }
                pc = 0x521E4F;
                continue;
            }
            0x521E4F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x521E55 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x2C10;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521E60);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x521E60); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521D20, 0x521E60);
                fl_a = self.m.r32(ebp.wrapping_add(0x2C28)); fl_b = 0x12D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521E8C; continue; }
                pc = 0x521E6C;
                continue;
            }
            0x521E6C => {
                ecx = self.m.r32(esi.wrapping_add(0x10));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0x44B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x521E8C; continue; }
                pc = 0x521E7B;
                continue;
            }
            0x521E7B => {
                let addo = 0x2C10;
                ebp = ebp.wrapping_add(0x2C10);
                fl_a = ebp; fl_b = addo;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x18;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521E8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x521E8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521D20, 0x521E8C);
                pc = 0x521E8C;
                continue;
            }
            0x521E8C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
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

    /// WA 0x521ea0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_521ea0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x521EA0, 0);
        let mut pc = 0x521EA0u32;
        loop {
            match pc {
            0x521EA0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0xC));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x2C28)); fl_b = 0xFFFFFFFF;
                ebx = 1;
                { let v = 0x2C10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x521F2F; continue; }
                pc = 0x521EC1;
                continue;
            }
            0x521EC1 => {
                ecx = self.m.r32(edi);
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521ED5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x521ED5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521EA0, 0x521ED5);
                let addo = 0x2C10;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x2C10)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x1EB0)); fl_b = ebp;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521FAB; continue; }
                pc = 0x521EED;
                continue;
            }
            0x521EED => {
                edi = esi.wrapping_add(0x518);
                pc = 0x521EF3;
                continue;
            }
            0x521EF3 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(edi); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521F1A; continue; }
                pc = 0x521EF9;
                continue;
            }
            0x521EF9 => {
                eax = edi.wrapping_sub(0x4F8);
                pc = 0x521F00;
                continue;
            }
            0x521F00 => {
                edx = self.m.r32(eax);
                fl_a = edx; fl_b = 0x84;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521F0F; continue; }
                pc = 0x521F0A;
                continue;
            }
            0x521F0A => {
                let addo = 0xFFFFFFFE;
                edx = edx.wrapping_add(0xFFFFFFFE);
                fl_a = edx; fl_b = addo;
                self.m.w32(eax, (edx));
                pc = 0x521F0F;
                continue;
            }
            0x521F0F => {
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(edi);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521F00; continue; }
                pc = 0x521F1A;
                continue;
            }
            0x521F1A => {
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                let addo = 0x51C;
                edi = edi.wrapping_add(0x51C);
                fl_a = edi; fl_b = addo;
                fl_a = ebp; fl_b = self.m.r32(esi.wrapping_add(0x1EB0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521EF3; continue; }
                pc = 0x521F2A;
                continue;
            }
            0x521F2A => {
                pc = 0x521FAB;
                continue;
            }
            0x521F2F => {
                edx = self.m.r32(edi);
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x521F3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x521F3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x521EA0, 0x521F3D);
                let addo = 0x2C10;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x2C10)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0xC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x2C28)); fl_b = 0x12D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x521FAB; continue; }
                pc = 0x521F56;
                continue;
            }
            0x521F56 => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0x44B)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x521FAB; continue; }
                pc = 0x521F65;
                continue;
            }
            0x521F65 => {
                ecx = eax.wrapping_add(3);
                eax = self.m.r32(edi);
                ecx = ecx & 0xFFFFFFFC;
                fl_a = ecx; fl_b = 0;
                self.m.w32(edi.wrapping_add(0xC), (ecx));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax);
                self.m.w32(esi.wrapping_add(0x2C10), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                self.m.w32(esi.wrapping_add(0x2C14), (edx));
                ecx = self.m.r32(eax.wrapping_add(8));
                self.m.w32(esi.wrapping_add(0x2C18), (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(0x2C1C), (edx));
                ecx = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(esi.wrapping_add(0x2C20), (ecx));
                edx = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(esi.wrapping_add(0x2C24), (edx));
                let addo = 0x18;
                { let v = (self.m.r32(edi.wrapping_add(0xC)).wrapping_add(0x18)); self.m.w32(edi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(edi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x521FAB;
                continue;
            }
            0x521FAB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x1EB0)); fl_b = ebx;
                self.m.w32(esi.wrapping_add(0x2C30), (eax));
                self.m.w32(esi.wrapping_add(0x2C34), (eax));
                self.m.w32(esi.wrapping_add(0x2C38), (eax));
                self.m.w32(esi.wrapping_add(0x2C3C), (eax));
                ecx = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522022; continue; }
                pc = 0x521FCF;
                continue;
            }
            0x521FCF => {
                edx = esi.wrapping_add(0x510);
                pc = 0x521FD9;
                continue;
            }
            0x521FD7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x521FD9;
                continue;
            }
            0x521FD9 => {
                fl_a = self.m.r32(edx.wrapping_add(4)); fl_b = eax;
                if fl_a == fl_b { pc = 0x522012; continue; }
                pc = 0x521FDE;
                continue;
            }
            0x521FDE => {
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x2C30)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x2C30), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x2C30)); fl_b = addo;
                self.m.w32(esi.wrapping_add(0x2C40), (ecx));
                eax = self.m.r32(edx);
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x2C44), (eax));
                if (fl_a as i32) < 0 { pc = 0x522012; continue; }
                pc = 0x521FF6;
                continue;
            }
            0x521FF6 => {
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x2C34)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x2C34), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x2C34)); fl_b = addo;
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x2C2C));
                if fl_a != fl_b { pc = 0x52200C; continue; }
                pc = 0x522004;
                continue;
            }
            0x522004 => {
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x2C38)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x2C38), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x2C38)); fl_b = addo;
                pc = 0x522012;
                continue;
            }
            0x52200C => {
                let addo = ebx;
                { let v = (self.m.r32(esi.wrapping_add(0x2C3C)).wrapping_add(ebx)); self.m.w32(esi.wrapping_add(0x2C3C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x2C3C)); fl_b = addo;
                pc = 0x522012;
                continue;
            }
            0x522012 => {
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                let addo = 0x51C;
                edx = edx.wrapping_add(0x51C);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x1EB0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x521FD7; continue; }
                pc = 0x522022;
                continue;
            }
            0x522022 => {
                edi = self.m.r32(esp);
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

    /// WA 0x522030 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522030(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522030, 0);
        let mut pc = 0x522030u32;
        loop {
            match pc {
            0x522030 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 1;
                fl_a = self.m.r32(eax.wrapping_add(0x1EB0)); fl_b = esi;
                self.m.w32(eax.wrapping_add(0x2C2C), (edi));
                self.m.w32(eax.wrapping_add(0x2C34), (0));
                self.m.w32(eax.wrapping_add(0x2C38), (0));
                self.m.w32(eax.wrapping_add(0x2C3C), (0));
                edx = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5220A3; continue; }
                pc = 0x522064;
                continue;
            }
            0x522064 => {
                ecx = eax.wrapping_add(0x510);
                pc = 0x522070;
                continue;
            }
            0x522070 => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x522093; continue; }
                pc = 0x522076;
                continue;
            }
            0x522076 => {
                fl_a = self.m.r32(ecx); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522093; continue; }
                pc = 0x52207B;
                continue;
            }
            0x52207B => {
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x2C34)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x2C34), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C34)); fl_b = addo;
                fl_a = self.m.r32(ecx); fl_b = edi;
                if fl_a != fl_b { pc = 0x52208D; continue; }
                pc = 0x522085;
                continue;
            }
            0x522085 => {
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x2C38)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x2C38), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C38)); fl_b = addo;
                pc = 0x522093;
                continue;
            }
            0x52208D => {
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x2C3C)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x2C3C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C3C)); fl_b = addo;
                pc = 0x522093;
                continue;
            }
            0x522093 => {
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                let addo = 0x51C;
                ecx = ecx.wrapping_add(0x51C);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x1EB0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x522070; continue; }
                pc = 0x5220A3;
                continue;
            }
            0x5220A3 => {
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

    /// 0x5220B0 (team arena world +0x4628, GameInfo): the alliances' ammo and delays, the teams and worms from the GameInfo team blocks
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5220b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5220B0, 0);
        let mut pc = 0x5220B0u32;
        loop {
            match pc {
            0x5220B0 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(edi.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0xA;
                self.m.w8(esp.wrapping_add(0x13), (((fl_a as i32) < (fl_b as i32)) as u32) as u8);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x2C28), (eax));
                self.m.w32(esi, (ebx));
                self.m.w32(esi.wrapping_add(4), (ebx));
                fl_a = (((self.m.r8(edi.wrapping_add(0xD0BC)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a <= fl_b { pc = 0x52218C; continue; }
                pc = 0x5220EA;
                continue;
            }
            0x5220EA => {
                eax = esi.wrapping_add(0x2C10);
                ecx = edi.wrapping_add(0xD14E);
                edx = esi.wrapping_add(0x1FD0);
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x522110;
                continue;
            }
            0x522110 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edx = 0x47;
                pc = 0x522120;
                continue;
            }
            0x522120 => {
                ebp = (((self.m.r16(ecx.wrapping_sub(0x8E)) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(eax.wrapping_sub(0x11C), (ebp));
                ebp = (((self.m.r16(ecx) as u32) as u16 as i16 as i32) as u32);
                self.m.w32(eax, (ebp));
                fl_a = self.m.r32(esi.wrapping_add(0x2C28)); fl_b = 0x196;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x522148; continue; }
                pc = 0x52213E;
                continue;
            }
            0x52213E => {
                fl_a = self.m.r32(eax.wrapping_sub(0x11C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x522148; continue; }
                pc = 0x522146;
                continue;
            }
            0x522146 => {
                self.m.w32(eax, (ebx));
                pc = 0x522148;
                continue;
            }
            0x522148 => {
                let addo = 2;
                ecx = ecx.wrapping_add(2);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x522120; continue; }
                pc = 0x522153;
                continue;
            }
            0x522153 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0x238;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(0x238)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                self.m.w32(ecx, (ebx));
                edx = (self.m.r8(edi.wrapping_add(0xD0BC)) as u32);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x11E;
                ecx = ecx.wrapping_add(0x11E);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522110; continue; }
                pc = 0x52218C;
                continue;
            }
            0x52218C => {
                eax = (self.m.r8(edi.wrapping_add(0xD0BC)) as u32);
                self.m.w32(esi.wrapping_add(0x2C04), (eax));
                self.m.w32(esi.wrapping_add(0x2C48), (ebx));
                self.m.w32(esi.wrapping_add(0x2C4C), (ebx));
                self.m.w32(esi.wrapping_add(0x2C50), (ebx));
                self.m.w32(esi.wrapping_add(0x2C54), (ebx));
                self.m.w32(esi.wrapping_add(0x2C58), (ebx));
                self.m.w32(esi.wrapping_add(0x2C5C), (ebx));
                self.m.w32(esi.wrapping_add(0x2C60), (ebx));
                self.m.w32(esi.wrapping_add(0x2C64), (ebx));
                self.m.w32(esi.wrapping_add(0x2C68), (ebx));
                self.m.w32(esi.wrapping_add(0x2C6C), (ebx));
                self.m.w32(esi.wrapping_add(0x2C70), (ebx));
                self.m.w32(esi.wrapping_add(0x2C74), (ebx));
                self.m.w32(esi.wrapping_add(0x2C78), (ebx));
                fl_a = (((self.m.r8(edi.wrapping_add(0x44C)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if fl_a <= fl_b { pc = 0x5223B1; continue; }
                pc = 0x5221F7;
                continue;
            }
            0x5221F7 => {
                let addo = 0x456;
                edi = edi.wrapping_add(0x456);
                fl_a = edi; fl_b = addo;
                ebp = esi.wrapping_add(8);
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                pc = 0x522204;
                continue;
            }
            0x522204 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52221E; continue; }
                pc = 0x52220A;
                continue;
            }
            0x52220A => {
                edx = ebp;
                eax = edi;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                pc = 0x522210;
                continue;
            }
            0x522210 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(eax.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x522210; continue; }
                pc = 0x52221C;
                continue;
            }
            0x52221C => {
                pc = 0x52222A;
                continue;
            }
            0x52221E => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522227);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x522227); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5220B0, 0x522227);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52222A;
                continue;
            }
            0x52222A => {
                fl_a = (((self.m.r8(edi.wrapping_add(0xBAE)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if fl_a <= fl_b { pc = 0x52231E; continue; }
                pc = 0x52223E;
                continue;
            }
            0x52223E => {
                let addo = 0xA6E;
                edi = edi.wrapping_add(0xA6E);
                fl_a = edi; fl_b = addo;
                esi = ebp.wrapping_add(0x90);
                pc = 0x522250;
                continue;
            }
            0x522250 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x52226E; continue; }
                pc = 0x522256;
                continue;
            }
            0x522256 => {
                eax = edi.wrapping_add(3);
                edx = esi;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x522260;
                continue;
            }
            0x522260 => {
                ecx = (ecx & !0xFF) | (((self.m.r8(eax) as u32)) & 0xFF);
                self.m.w8(eax.wrapping_add(edx.wrapping_mul(1)), ((ecx & 0xFF)) as u8);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a != fl_b { pc = 0x522260; continue; }
                pc = 0x52226C;
                continue;
            }
            0x52226C => {
                pc = 0x52227D;
                continue;
            }
            0x52226E => {
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi.wrapping_add(3);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52227A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x52227A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5220B0, 0x52227A);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                pc = 0x52227D;
                continue;
            }
            0x52227D => {
                self.m.w32(esi.wrapping_sub(0x78), (0x64));
                self.m.w32(esi.wrapping_sub(0x24), (ebx));
                edx = (self.m.r16(edi) as u32);
                self.m.w32(esi.wrapping_sub(0x20), (edx));
                eax = (self.m.r16(edi) as u32);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esi.wrapping_sub(0x1C), (eax));
                eax = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esi.wrapping_sub(0x18), (ebx));
                self.m.w32(esi.wrapping_sub(0x14), (ebx));
                self.m.w32(esi.wrapping_sub(0x10), (ebx));
                self.m.w32(esi.wrapping_sub(0xC), (ebx));
                self.m.w32(esi.wrapping_sub(4), (ebx));
                self.m.w32(esi.wrapping_sub(0x68), (ebx));
                self.m.w32(esi.wrapping_sub(0x64), (ebx));
                self.m.w32(esi.wrapping_sub(0x74), (ebx));
                self.m.w32(esi.wrapping_sub(0x6C), (ebx));
                self.m.w32(esi.wrapping_sub(0x60), (ebx));
                self.m.w32(esi.wrapping_sub(0x5C), (ebx));
                self.m.w32(esi.wrapping_sub(0x58), (ebx));
                self.m.w32(esi.wrapping_sub(0x54), (ebx));
                self.m.w32(esi.wrapping_sub(0x50), (ebx));
                self.m.w32(esi.wrapping_sub(0x4C), (ebx));
                self.m.w32(esi.wrapping_sub(0x48), (ebx));
                self.m.w32(esi.wrapping_sub(0x44), (ebx));
                self.m.w32(esi.wrapping_sub(0x40), (ebx));
                self.m.w32(esi.wrapping_sub(0x3C), (ebx));
                self.m.w32(esi.wrapping_sub(0x38), (ebx));
                self.m.w32(esi.wrapping_sub(0x34), (ebx));
                self.m.w32(esi.wrapping_sub(0x30), (ebx));
                self.m.w32(esi.wrapping_sub(0x2C), (ebx));
                self.m.w32(esi.wrapping_sub(0x28), (ebx));
                self.m.w32(esi.wrapping_sub(8), (ebx));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                ecx = (self.m.r16(edi) as u32);
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                ecx = (self.m.r8(edx.wrapping_add(0xBAE)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x28;
                edi = edi.wrapping_add(0x28);
                fl_a = edi; fl_b = addo;
                let addo = 0x9C;
                esi = esi.wrapping_add(0x9C);
                fl_a = esi; fl_b = addo;
                fl_a = eax; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522250; continue; }
                pc = 0x522318;
                continue;
            }
            0x522318 => {
                esi = self.m.r32(esp.wrapping_add(0x28));
                edi = edx;
                pc = 0x52231E;
                continue;
            }
            0x52231E => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ebp.wrapping_add(0x4F8), (ebx));
                self.m.w32(ebp.wrapping_add(0x504), (ebx));
                edx = (((self.m.r8(edi.wrapping_sub(6)) as u32) as u8 as i8 as i32) as u32);
                self.m.w32(ebp.wrapping_add(0x508), (edx));
                self.m.w32(ebp.wrapping_add(0x14), (eax));
                ecx = (self.m.r8(edi.wrapping_add(0xBAE)) as u32);
                eax = self.m.r32(ebp.wrapping_add(0x508));
                fl_a = eax; fl_b = 0xD;
                self.m.w32(ebp.wrapping_add(0x510), (ecx));
                self.m.w32(ebp.wrapping_add(0x50C), (ebx));
                self.m.w32(ebp.wrapping_add(0x500), (ebx));
                self.m.w32(ebp.wrapping_add(0x514), (ebx));
                edx = (self.m.r8(edi.wrapping_sub(4)) as u32);
                self.m.w32(ebp.wrapping_add(0x4FC), (edx));
                if fl_a >= fl_b { pc = 0x522377; continue; }
                pc = 0x52236F;
                continue;
            }
            0x52236F => {
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2C48)).wrapping_add(1)); self.m.w32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2C48), v); }
                fl_a = self.m.r32(esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2C48)); fl_b = addo;
                pc = 0x522377;
                continue;
            }
            0x522377 => {
                eax = (((self.m.r8(edi.wrapping_sub(3)) as u32) as u8 as i8 as i32) as u32);
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                self.m.w32(ebp.wrapping_add(0x518), (eax));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = (self.m.r8(ecx.wrapping_add(0x44C)) as u32);
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0xBB8;
                edi = edi.wrapping_add(0xBB8);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                ebp = ebp.wrapping_add(0x51C);
                fl_a = ebp; fl_b = addo;
                fl_a = eax; fl_b = edx;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522204; continue; }
                pc = 0x5223AF;
                continue;
            }
            0x5223AF => {
                edi = ecx;
                pc = 0x5223B1;
                continue;
            }
            0x5223B1 => {
                eax = (self.m.r8(edi.wrapping_add(0x44C)) as u32);
                self.m.w32(esi.wrapping_add(0x1EB0), (eax));
                ecx = (((self.m.r8(edi.wrapping_add(0xD9DD)) as u32) as u8 as i8 as i32) as u32);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x2C30), (ebx));
                self.m.w32(esi.wrapping_add(0x2C34), (ebx));
                self.m.w32(esi.wrapping_add(0x2C38), (ebx));
                self.m.w32(esi.wrapping_add(0x2C3C), (ebx));
                self.m.w32(esi.wrapping_add(0x2C2C), (ecx));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x14;
                esp = esp.wrapping_add(0x14);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5223f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5223f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5223F0, 0);
        let mut pc = 0x5223F0u32;
        loop {
            match pc {
            0x5223F0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = edx.wrapping_mul(0x9C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2C7C)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2C7C), v); }
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2C7C)); fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                edi = edi.wrapping_mul(0x51C);
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                let addo = eax;
                edx = edx.wrapping_add(eax);
                fl_a = edx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_sub(0x53C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x522439; continue; }
                pc = 0x522426;
                continue;
            }
            0x522426 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2C94)).wrapping_add(1)); self.m.w32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2C94), v); }
                fl_a = self.m.r32(eax.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x2C94)); fl_b = addo;
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5224C8; continue; }
                pc = 0x522436;
                continue;
            }
            0x522436 => {
                let addo = 1;
                { let v = (self.m.r32(eax).wrapping_add(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                pc = 0x522439;
                continue;
            }
            0x522439 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a == 0 { pc = 0x5224C8; continue; }
                pc = 0x522441;
                continue;
            }
            0x522441 => {
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(4)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(4), v); }
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = addo;
                esi = self.m.r32(esp.wrapping_add(0x1C));
                let addo = ebx;
                { let v = (self.m.r32(edx.wrapping_sub(0x528)).wrapping_add(ebx)); self.m.w32(edx.wrapping_sub(0x528), v); }
                fl_a = self.m.r32(edx.wrapping_sub(0x528)); fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5224C8; continue; }
                pc = 0x522452;
                continue;
            }
            0x522452 => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5224C8; continue; }
                pc = 0x522456;
                continue;
            }
            0x522456 => {
                esi = esi.wrapping_mul(0x51C);
                ebp = self.m.r32(esi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4));
                fl_a = ebp; fl_b = self.m.r32(edi.wrapping_add(eax.wrapping_mul(1)).wrapping_add(4));
                if fl_a != fl_b { pc = 0x52248E; continue; }
                pc = 0x522466;
                continue;
            }
            0x522466 => {
                ecx = ecx.wrapping_mul(0x9C);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x52C)).wrapping_add(ebx)); self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x52C), v); }
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x52C)); fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_sub(0x53C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5224C8; continue; }
                pc = 0x522480;
                continue;
            }
            0x522480 => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_sub(0x530)).wrapping_add(1)); self.m.w32(eax.wrapping_sub(0x530), v); }
                fl_a = self.m.r32(eax.wrapping_sub(0x530)); fl_b = addo;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52248E => {
                edi = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(edx.wrapping_sub(0x504), (ecx));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx.wrapping_sub(0x508), (edi));
                let addo = ebx;
                { let v = (self.m.r32(eax.wrapping_sub(0x534)).wrapping_add(ebx)); self.m.w32(eax.wrapping_sub(0x534), v); }
                fl_a = self.m.r32(eax.wrapping_sub(0x534)); fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_sub(0x53C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5224C8; continue; }
                pc = 0x5224B7;
                continue;
            }
            0x5224B7 => {
                ecx = 1;
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_sub(0x538)).wrapping_add(ecx)); self.m.w32(eax.wrapping_sub(0x538), v); }
                fl_a = self.m.r32(eax.wrapping_sub(0x538)); fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_sub(0x524)).wrapping_add(ecx)); self.m.w32(eax.wrapping_sub(0x524), v); }
                fl_a = self.m.r32(eax.wrapping_sub(0x524)); fl_b = addo;
                pc = 0x5224C8;
                continue;
            }
            0x5224C8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5224d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5224d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5224D0, 0);
        let mut pc = 0x5224D0u32;
        loop {
            match pc {
            0x5224D0 => {
                ecx = ecx.wrapping_mul(0x51C);
                eax = 0;
                fl_a = 0; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_sub(0x10)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5224E0; continue; }
                pc = 0x5224DF;
                continue;
            }
            0x5224DF => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5224E0 => {
                edx = self.m.r32(ecx.wrapping_sub(4));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5224FD; continue; }
                pc = 0x5224E7;
                continue;
            }
            0x5224E7 => {
                let addo = 0xFFFFFB60;
                ecx = ecx.wrapping_add(0xFFFFFB60);
                fl_a = ecx; fl_b = addo;
                pc = 0x5224F0;
                continue;
            }
            0x5224F0 => {
                let addo = self.m.r32(ecx);
                eax = eax.wrapping_add(self.m.r32(ecx));
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5224F0; continue; }
                pc = 0x5224FD;
                continue;
            }
            0x5224FD => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x522500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522500, 0);
        let mut pc = 0x522500u32;
        loop {
            match pc {
            0x522500 => {
                fl_a = esi & esi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != 0 { pc = 0x52254D; continue; }
                pc = 0x522505;
                continue;
            }
            0x522505 => {
                edx = edx.wrapping_mul(0x51C);
                fl_a = self.m.r32(edx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(8)); fl_b = esi;
                ecx = edx.wrapping_add(eax.wrapping_mul(1));
                if fl_a == fl_b { pc = 0x52259A; continue; }
                pc = 0x522518;
                continue;
            }
            0x522518 => {
                edx = edx | 0xFFFFFFFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0x2C30)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0x2C30), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C30)); fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_sub(0xC)); fl_b = esi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52259A; continue; }
                pc = 0x522526;
                continue;
            }
            0x522526 => {
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0x2C34)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0x2C34), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C34)); fl_b = addo;
                edi = self.m.r32(ecx.wrapping_sub(0xC));
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x2C2C));
                if fl_a != fl_b { pc = 0x522542; continue; }
                pc = 0x522537;
                continue;
            }
            0x522537 => {
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0x2C38)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0x2C38), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C38)); fl_b = addo;
                self.m.w32(ecx.wrapping_sub(8), (esi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x522542 => {
                let addo = edx;
                { let v = (self.m.r32(eax.wrapping_add(0x2C3C)).wrapping_add(edx)); self.m.w32(eax.wrapping_add(0x2C3C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C3C)); fl_b = addo;
                self.m.w32(ecx.wrapping_sub(8), (esi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52254D => {
                ecx = edx;
                ecx = ecx.wrapping_mul(0x51C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_sub(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52259A; continue; }
                pc = 0x52255D;
                continue;
            }
            0x52255D => {
                edi = 1;
                let addo = edi;
                { let v = (self.m.r32(eax.wrapping_add(0x2C30)).wrapping_add(edi)); self.m.w32(eax.wrapping_add(0x2C30), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C30)); fl_b = addo;
                self.m.w32(eax.wrapping_add(0x2C40), (edx));
                edx = self.m.r32(ecx.wrapping_sub(0xC));
                fl_a = edx & edx; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x2C44), (edx));
                if (fl_a as i32) < 0 { pc = 0x52259A; continue; }
                pc = 0x52257B;
                continue;
            }
            0x52257B => {
                let addo = edi;
                { let v = (self.m.r32(eax.wrapping_add(0x2C34)).wrapping_add(edi)); self.m.w32(eax.wrapping_add(0x2C34), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C34)); fl_b = addo;
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x2C2C));
                if fl_a != fl_b { pc = 0x522594; continue; }
                pc = 0x522589;
                continue;
            }
            0x522589 => {
                let addo = edi;
                { let v = (self.m.r32(eax.wrapping_add(0x2C38)).wrapping_add(edi)); self.m.w32(eax.wrapping_add(0x2C38), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C38)); fl_b = addo;
                self.m.w32(ecx.wrapping_sub(8), (esi));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x522594 => {
                let addo = edi;
                { let v = (self.m.r32(eax.wrapping_add(0x2C3C)).wrapping_add(edi)); self.m.w32(eax.wrapping_add(0x2C3C), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x2C3C)); fl_b = addo;
                pc = 0x52259A;
                continue;
            }
            0x52259A => {
                self.m.w32(ecx.wrapping_sub(8), (esi));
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

    /// WA 0x5225a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5225a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5225A0, 0);
        let mut pc = 0x5225A0u32;
        loop {
            match pc {
            0x5225A0 => {
                eax = eax.wrapping_mul(0x51C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax.wrapping_sub(4));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5225C9; continue; }
                pc = 0x5225B2;
                continue;
            }
            0x5225B2 => {
                let addo = 0xFFFFFB60;
                eax = eax.wrapping_add(0xFFFFFB60);
                fl_a = eax; fl_b = addo;
                pc = 0x5225B7;
                continue;
            }
            0x5225B7 => {
                fl_a = self.m.r32(eax); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5225BF; continue; }
                pc = 0x5225BC;
                continue;
            }
            0x5225BC => {
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                pc = 0x5225BF;
                continue;
            }
            0x5225BF => {
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5225B7; continue; }
                pc = 0x5225C9;
                continue;
            }
            0x5225C9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx; fl_b = 1;
                eax = (eax & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5225e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5225e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5225E0, 0);
        let mut pc = 0x5225E0u32;
        loop {
            match pc {
            0x5225E0 => {
                ecx = eax;
                ecx = ecx.wrapping_mul(0x51C);
                ecx = self.m.r32(ecx.wrapping_add(esi.wrapping_mul(1)).wrapping_add(4));
                ecx = ecx.wrapping_mul(0x8E);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx.wrapping_add(edx.wrapping_mul(1));
                fl_a = self.m.r32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x1FD0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52261E; continue; }
                pc = 0x522600;
                continue;
            }
            0x522600 => {
                fl_a = self.m.r32(esi.wrapping_add(0x2C0C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x52261A; continue; }
                pc = 0x522609;
                continue;
            }
            0x522609 => {
                fl_a = self.m.r32(esi.wrapping_add(0x2C28)); fl_b = 0x1E4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52261E; continue; }
                pc = 0x522615;
                continue;
            }
            0x522615 => {
                fl_a = edx; fl_b = 0x28;
                if fl_a == fl_b { pc = 0x52261E; continue; }
                pc = 0x52261A;
                continue;
            }
            0x52261A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52261E => {
                fl_a = self.m.r32(esi.wrapping_add(0x2C28)); fl_b = 0xFFFFFFFE;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522637; continue; }
                pc = 0x522627;
                continue;
            }
            0x522627 => {
                fl_a = edx; fl_b = 0x3B;
                if fl_a != fl_b { pc = 0x522637; continue; }
                pc = 0x52262C;
                continue;
            }
            0x52262C => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522633);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5225a0(&mut r) { self.gen_bt.push(0x522633); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5225E0, 0x522633);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52261A; continue; }
                pc = 0x522637;
                continue;
            }
            0x522637 => {
                eax = self.m.r32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x1EB4));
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

    /// WA 0x522640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522640, 0);
        let mut pc = 0x522640u32;
        loop {
            match pc {
            0x522640 => {
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4));
                eax = eax.wrapping_mul(0x8E);
                let addo = self.m.r32(esp.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1EB4);
                ecx = self.m.r32(eax);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x522676; continue; }
                pc = 0x522665;
                continue;
            }
            0x522665 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x522672; continue; }
                pc = 0x522669;
                continue;
            }
            0x522669 => {
                self.m.w32(eax, (0xFFFFFFFF));
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x522672 => {
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                pc = 0x522676;
                continue;
            }
            0x522676 => {
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x522680 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522680(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522680, 0);
        let mut pc = 0x522680u32;
        loop {
            match pc {
            0x522680 => {
                eax = eax.wrapping_mul(0x51C);
                eax = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(4));
                eax = eax.wrapping_mul(0x8E);
                let addo = self.m.r32(esp.wrapping_add(4));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(4)));
                fl_a = eax; fl_b = addo;
                eax = ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1EB4);
                ecx = self.m.r32(eax);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5226A6; continue; }
                pc = 0x5226A1;
                continue;
            }
            0x5226A1 => {
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                pc = 0x5226A6;
                continue;
            }
            0x5226A6 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5226b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5226b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5226B0, 0);
        let mut pc = 0x5226B0u32;
        loop {
            match pc {
            0x5226B0 => {
                eax = eax.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0x9C);
                let addo = self.m.r32(esp.wrapping_add(4));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(4)));
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(0x598));
                let addo = 0xFFFFFF80;
                eax = eax.wrapping_add(0xFFFFFF80);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 9;
                if fl_a > fl_b { pc = 0x5226E5; continue; }
                pc = 0x5226CF;
                continue;
            }
            0x5226CF => {
                eax = (self.m.r8(eax.wrapping_add(0x5226F4)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x5226EC));
                continue;
            }
            0x5226DD => {
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5226E5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x522700 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522700(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522700, 0);
        let mut pc = 0x522700u32;
        loop {
            match pc {
            0x522700 => {
                edx = self.m.r32(esp.wrapping_add(8));
                eax = eax.wrapping_mul(0x51C);
                ecx = ecx.wrapping_mul(0x9C);
                let addo = self.m.r32(esp.wrapping_add(4));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(4)));
                fl_a = eax; fl_b = addo;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(eax.wrapping_sub(0x508));
                self.m.w32(edx, (ecx));
                eax = self.m.r32(eax.wrapping_sub(0x504));
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x522730 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522730(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522730, 0);
        let mut pc = 0x522730u32;
        loop {
            match pc {
            0x522730 => {
                eax = self.m.r32(esp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                ecx = self.m.r32(ebx.wrapping_add(0x1EB0));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(eax.wrapping_add(0x1560), (ecx));
                fl_a = self.m.r32(ebx.wrapping_add(0x1EB0)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x522876; continue; }
                pc = 0x52275D;
                continue;
            }
            0x52275D => {
                edx = ebx.wrapping_add(0x518);
                edi = eax.wrapping_add(0x39C);
                pc = 0x522770;
                continue;
            }
            0x522770 => {
                ecx = self.m.r32(edx.wrapping_sub(0x18));
                self.m.w32(edi.wrapping_add(4), (ecx));
                ecx = self.m.r32(edx.wrapping_sub(0xC));
                self.m.w32(edi, (ecx));
                ecx = self.m.r32(edx);
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_sub(4), (ecx));
                fl_a = self.m.r32(edx); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x522853; continue; }
                pc = 0x52278A;
                continue;
            }
            0x52278A => {
                ecx = edi.wrapping_sub(0x380);
                eax = edx.wrapping_sub(0x4A0);
                pc = 0x522796;
                continue;
            }
            0x522796 => {
                ebp = self.m.r32(eax.wrapping_sub(4));
                self.m.w32(ecx.wrapping_sub(4), (ebp));
                ebp = self.m.r32(eax);
                self.m.w32(ecx, (ebp));
                ebp = self.m.r32(eax.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(4), (ebp));
                ebp = self.m.r32(eax.wrapping_add(0x18));
                self.m.w32(ecx.wrapping_add(8), (ebp));
                ebp = self.m.r32(eax.wrapping_add(8));
                self.m.w32(ecx.wrapping_add(0xC), (ebp));
                ebp = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(ecx.wrapping_add(0x10), (ebp));
                ebp = self.m.r32(eax.wrapping_add(0x10));
                self.m.w32(ecx.wrapping_add(0x14), (ebp));
                ebp = self.m.r32(eax.wrapping_add(0x14));
                self.m.w32(ecx.wrapping_add(0x18), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x54));
                self.m.w32(ecx.wrapping_add(0x1C), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x50));
                self.m.w32(ecx.wrapping_add(0x20), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x4C));
                self.m.w32(ecx.wrapping_add(0x24), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x48));
                self.m.w32(ecx.wrapping_add(0x28), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x44));
                self.m.w32(ecx.wrapping_add(0x2C), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x40));
                self.m.w32(ecx.wrapping_add(0x30), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x3C));
                self.m.w32(ecx.wrapping_add(0x34), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x38));
                self.m.w32(ecx.wrapping_add(0x38), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x34));
                self.m.w32(ecx.wrapping_add(0x3C), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x30));
                self.m.w32(ecx.wrapping_add(0x40), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x2C));
                self.m.w32(ecx.wrapping_add(0x44), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x28));
                self.m.w32(ecx.wrapping_add(0x48), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x24));
                self.m.w32(ecx.wrapping_add(0x4C), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x20));
                self.m.w32(ecx.wrapping_add(0x50), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x1C));
                self.m.w32(ecx.wrapping_add(0x54), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x18));
                self.m.w32(ecx.wrapping_add(0x58), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x14));
                self.m.w32(ecx.wrapping_add(0x5C), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0x10));
                self.m.w32(ecx.wrapping_add(0x60), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(0xC));
                self.m.w32(ecx.wrapping_add(0x64), (ebp));
                ebp = self.m.r32(eax.wrapping_sub(8));
                self.m.w32(ecx.wrapping_add(0x68), (ebp));
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 0x9C;
                eax = eax.wrapping_add(0x9C);
                fl_a = eax; fl_b = addo;
                let addo = 0x70;
                ecx = ecx.wrapping_add(0x70);
                fl_a = ecx; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(edx);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522796; continue; }
                pc = 0x52284F;
                continue;
            }
            0x52284F => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x522853;
                continue;
            }
            0x522853 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 0x38C;
                edi = edi.wrapping_add(0x38C);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                edx = edx.wrapping_add(0x51C);
                fl_a = edx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x1EB0));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522770; continue; }
                pc = 0x522876;
                continue;
            }
            0x522876 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C04));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x18B8), (edx));
                fl_a = self.m.r32(ebx.wrapping_add(0x2C04)); fl_b = edi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5228C9; continue; }
                pc = 0x52288C;
                continue;
            }
            0x52288C => {
                esi = ebx.wrapping_add(0x1EB4);
                let addo = 0x1564;
                eax = eax.wrapping_add(0x1564);
                fl_a = eax; fl_b = addo;
                pc = 0x5228A0;
                continue;
            }
            0x5228A0 => {
                ecx = esi;
                edx = 0x47;
                pc = 0x5228A7;
                continue;
            }
            0x5228A7 => {
                ebp = (ebp & !0xFFFF) | (((self.m.r16(ecx) as u32)) & 0xFFFF);
                self.m.w16(eax, ((ebp & 0xFFFF)) as u16);
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                let addo = 2;
                eax = eax.wrapping_add(2);
                fl_a = eax; fl_b = addo;
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x5228A7; continue; }
                pc = 0x5228B8;
                continue;
            }
            0x5228B8 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x238;
                esi = esi.wrapping_add(0x238);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = self.m.r32(ebx.wrapping_add(0x2C04));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5228A0; continue; }
                pc = 0x5228C9;
                continue;
            }
            0x5228C9 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5228d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5228d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5228D0, 0);
        let mut pc = 0x5228D0u32;
        loop {
            match pc {
            0x5228D0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x1EB0));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52291F; continue; }
                pc = 0x5228E2;
                continue;
            }
            0x5228E2 => {
                esi = eax.wrapping_add(0x518);
                pc = 0x5228E8;
                continue;
            }
            0x5228E8 => {
                fl_a = self.m.r32(esi.wrapping_sub(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x522912; continue; }
                pc = 0x5228EE;
                continue;
            }
            0x5228EE => {
                edx = self.m.r32(esi);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x522912; continue; }
                pc = 0x5228F6;
                continue;
            }
            0x5228F6 => {
                ecx = esi.wrapping_sub(0x4F8);
                pc = 0x522900;
                continue;
            }
            0x522900 => {
                fl_a = self.m.r32(ecx); fl_b = 0x64;
                if fl_a == fl_b { pc = 0x522925; continue; }
                pc = 0x522905;
                continue;
            }
            0x522905 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522900; continue; }
                pc = 0x522912;
                continue;
            }
            0x522912 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5228E8; continue; }
                pc = 0x52291F;
                continue;
            }
            0x52291F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x522925 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x522930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522930, 0);
        let mut pc = 0x522930u32;
        loop {
            match pc {
            0x522930 => {
                eax = eax.wrapping_mul(0x51C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_sub(0x10)); fl_b = eax;
                if fl_a != fl_b { pc = 0x522964; continue; }
                pc = 0x52293F;
                continue;
            }
            0x52293F => {
                edx = self.m.r32(ecx.wrapping_sub(4));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x522962; continue; }
                pc = 0x522946;
                continue;
            }
            0x522946 => {
                let addo = 0xFFFFFB04;
                ecx = ecx.wrapping_add(0xFFFFFB04);
                fl_a = ecx; fl_b = addo;
                pc = 0x522950;
                continue;
            }
            0x522950 => {
                fl_a = self.m.r32(ecx); fl_b = 0x64;
                if fl_a == fl_b { pc = 0x522965; continue; }
                pc = 0x522955;
                continue;
            }
            0x522955 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522950; continue; }
                pc = 0x522962;
                continue;
            }
            0x522962 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x522964;
                continue;
            }
            0x522964 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x522965 => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x522970 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522970(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522970, 0);
        let mut pc = 0x522970u32;
        loop {
            match pc {
            0x522970 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(eax.wrapping_add(0x1EB0));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 1;
                fl_a = ebx; fl_b = edi;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5229C2; continue; }
                pc = 0x522982;
                continue;
            }
            0x522982 => {
                esi = eax.wrapping_add(0x518);
                pc = 0x522988;
                continue;
            }
            0x522988 => {
                fl_a = self.m.r32(esi.wrapping_sub(0xC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5229B5; continue; }
                pc = 0x52298E;
                continue;
            }
            0x52298E => {
                edx = self.m.r32(esi);
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x5229B5; continue; }
                pc = 0x522996;
                continue;
            }
            0x522996 => {
                ecx = esi.wrapping_sub(0x4F8);
                pc = 0x5229A0;
                continue;
            }
            0x5229A0 => {
                fl_a = self.m.r32(ecx); fl_b = 0x8B;
                if fl_a == fl_b { pc = 0x5229C8; continue; }
                pc = 0x5229A8;
                continue;
            }
            0x5229A8 => {
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                let addo = 0x9C;
                ecx = ecx.wrapping_add(0x9C);
                fl_a = ecx; fl_b = addo;
                fl_a = eax; fl_b = edx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5229A0; continue; }
                pc = 0x5229B5;
                continue;
            }
            0x5229B5 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 0x51C;
                esi = esi.wrapping_add(0x51C);
                fl_a = esi; fl_b = addo;
                fl_a = edi; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x522988; continue; }
                pc = 0x5229C2;
                continue;
            }
            0x5229C2 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5229C8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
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

    /// WA 0x5229e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5229e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5229E0, 0);
        let mut pc = 0x5229E0u32;
        loop {
            match pc {
            0x5229E0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x100)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x522A58; continue; }
                pc = 0x5229EC;
                continue;
            }
            0x5229EC => {
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(8)).wrapping_add(1)); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = addo;
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = ecx; fl_b = 8;
                if fl_a != fl_b { pc = 0x522A0E; continue; }
                pc = 0x5229F8;
                continue;
            }
            0x5229F8 => {
                ecx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(4), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                self.m.w32(eax.wrapping_add(8), (ebx));
                pc = 0x522A0E;
                continue;
            }
            0x522A0E => {
                ecx = self.m.r32(esi.wrapping_add(0x100));
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522A22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9230(&mut r) { self.gen_bt.push(0x522A22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5229E0, 0x522A22);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x100)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x522A52; continue; }
                pc = 0x522A2C;
                continue;
            }
            0x522A2C => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x522A30;
                continue;
            }
            0x522A30 => {
                edi = self.m.r32(eax);
                edx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(esp.wrapping_add(8), (ebx));
                ebx = (ebx & !0xFF) | (((self.m.r8(ecx.wrapping_add(esi.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(edx.wrapping_add(edi.wrapping_mul(1)), ((ebx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(eax).wrapping_add(1)); self.m.w32(eax, v); }
                fl_a = self.m.r32(eax); fl_b = addo;
                ebx = self.m.r32(esp.wrapping_add(8));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x100));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522A30; continue; }
                pc = 0x522A51;
                continue;
            }
            0x522A51 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x522A52;
                continue;
            }
            0x522A52 => {
                self.m.w32(esi.wrapping_add(0x100), (ebx));
                pc = 0x522A58;
                continue;
            }
            0x522A58 => {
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

    /// WA 0x522a60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522a60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522A60, 0);
        let mut pc = 0x522A60u32;
        loop {
            match pc {
            0x522A60 => {
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = ebp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x522BD6; continue; }
                pc = 0x522A71;
                continue;
            }
            0x522A71 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x522A73;
                continue;
            }
            0x522A73 => {
                edi = ebp.wrapping_sub(0xFF);
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x522A7F; continue; }
                pc = 0x522A7D;
                continue;
            }
            0x522A7D => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x522A7F;
                continue;
            }
            0x522A7F => {
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi; fl_b = ebp;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (0xFFFFFFFF));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x522B9B; continue; }
                pc = 0x522A95;
                continue;
            }
            0x522A95 => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x24));
                ecx = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x522ACC; continue; }
                pc = 0x522A9D;
                continue;
            }
            0x522A9D => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x522AA5;
                continue;
            }
            0x522AA1 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x522AA5;
                continue;
            }
            0x522AA5 => {
                fl_a = esi; fl_b = 0x111;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x522ACC; continue; }
                pc = 0x522AAD;
                continue;
            }
            0x522AAD => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                ebx = (ebx & !0xFF) | (((self.m.r8(edi.wrapping_add(edx.wrapping_mul(1))) as u32)) & 0xFF);
                fl_a = (((ebx & 0xFF)) & 0xFF); fl_b = (((self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1))) as u32)) & 0xFF);
                if fl_a != fl_b { pc = 0x522AC8; continue; }
                pc = 0x522AB9;
                continue;
            }
            0x522AB9 => {
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522AA1; continue; }
                pc = 0x522AC8;
                continue;
            }
            0x522AC8 => {
                ebx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x522ACC;
                continue;
            }
            0x522ACC => {
                edx = ebp;
                fl_a = edx; fl_b = ecx;
                edx = edx.wrapping_sub(ecx);
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                fl_a = ecx; fl_b = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522AF3; continue; }
                pc = 0x522AD9;
                continue;
            }
            0x522AD9 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x522AF3; continue; }
                pc = 0x522ADD;
                continue;
            }
            0x522ADD => {
                ebx = ecx;
                ecx = ebp;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                fl_a = ebx; fl_b = 0x111;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if fl_a == fl_b { pc = 0x522AFA; continue; }
                pc = 0x522AF3;
                continue;
            }
            0x522AF3 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = ebp;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522A95; continue; }
                pc = 0x522AFA;
                continue;
            }
            0x522AFA => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x522B9B; continue; }
                pc = 0x522B02;
                continue;
            }
            0x522B02 => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522B0B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5229e0(&mut r) { self.gen_bt.push(0x522B0B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522B0B);
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = self.m.r32(eax.wrapping_add(4));
                esi = ecx.wrapping_add(edx.wrapping_mul(1));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = 0x80;
                edx = (((edx as i32) >> ((ecx & 0xFF) & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = ((self.m.r8(esi) as u32) | (edx & 0xFF)) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(8)).wrapping_add(1)); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 8;
                if fl_a != fl_b { pc = 0x522B45; continue; }
                pc = 0x522B2A;
                continue;
            }
            0x522B2A => {
                ecx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(4), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
                self.m.w32(eax.wrapping_add(8), (0));
                pc = 0x522B45;
                continue;
            }
            0x522B45 => {
                fl_a = ebx; fl_b = 0x12;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x522B6E; continue; }
                pc = 0x522B4A;
                continue;
            }
            0x522B4A => {
                ecx = ebx.wrapping_sub(2);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522B58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9230(&mut r) { self.gen_bt.push(0x522B58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522B58);
                edx = self.m.r32(esp.wrapping_add(0x14));
                let addo = 0xFFFFFFFF;
                edx = edx.wrapping_add(0xFFFFFFFF);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522B6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9230(&mut r) { self.gen_bt.push(0x522B6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522B6A);
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                pc = 0x522BCA;
                continue;
            }
            0x522B6E => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522B7A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9230(&mut r) { self.gen_bt.push(0x522B7A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522B7A);
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522B89);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9230(&mut r) { self.gen_bt.push(0x522B89); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522B89);
                edx = ebx.wrapping_sub(0x12);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522B97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9230(&mut r) { self.gen_bt.push(0x522B97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522B97);
                let addo = ebx;
                ebp = ebp.wrapping_add(ebx);
                fl_a = ebp; fl_b = addo;
                pc = 0x522BCA;
                continue;
            }
            0x522B9B => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(esi.wrapping_add(0x100));
                edx = (edx & !0xFF) | (((self.m.r8(edx.wrapping_add(ebp.wrapping_mul(1))) as u32)) & 0xFF);
                self.m.w8(esi.wrapping_add(ecx.wrapping_mul(1)), ((edx & 0xFF)) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x100)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x100), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x100)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x100)); fl_b = 0x100;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522BC7; continue; }
                pc = 0x522BC2;
                continue;
            }
            0x522BC2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522BC7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5229e0(&mut r) { self.gen_bt.push(0x522BC7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522BC7);
                pc = 0x522BC7;
                continue;
            }
            0x522BC7 => {
                let addo = 1;
                ebp = ebp.wrapping_add(1);
                fl_a = ebp; fl_b = addo;
                pc = 0x522BCA;
                continue;
            }
            0x522BCA => {
                fl_a = ebp; fl_b = self.m.r32(esp.wrapping_add(0x24));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522A73; continue; }
                pc = 0x522BD4;
                continue;
            }
            0x522BD4 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x522BD6;
                continue;
            }
            0x522BD6 => {
                esi = self.m.r32(esp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522BDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5229e0(&mut r) { self.gen_bt.push(0x522BDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522BDF);
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = self.m.r32(eax.wrapping_add(4));
                esi = ecx.wrapping_add(edx.wrapping_mul(1));
                ecx = self.m.r32(eax.wrapping_add(8));
                edx = 0x80;
                edx = (((edx as i32) >> ((ecx & 0xFF) & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = ((self.m.r8(esi) as u32) | (edx & 0xFF)) as u8; self.m.w8(esi, v); }
                fl_a = (((self.m.r8(esi) as u32)) & 0xFF); fl_b = 0;
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(8)).wrapping_add(1)); self.m.w32(eax.wrapping_add(8), v); }
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 8;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != fl_b { pc = 0x522C1B; continue; }
                pc = 0x522C00;
                continue;
            }
            0x522C00 => {
                ecx = self.m.r32(eax);
                self.m.w32(eax.wrapping_add(4), (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax, (ecx));
                ecx = self.m.r32(eax.wrapping_add(0xC));
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)), (0) as u8);
                self.m.w32(eax.wrapping_add(8), (0));
                pc = 0x522C1B;
                continue;
            }
            0x522C1B => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522C27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9230(&mut r) { self.gen_bt.push(0x522C27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522C27);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522C33);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9230(&mut r) { self.gen_bt.push(0x522C33); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522A60, 0x522C33);
                eax = 0;
                fl_a = 0; fl_b = 0;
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

    /// WA 0x522d90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522d90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522D90, 0);
        let mut pc = 0x522D90u32;
        loop {
            match pc {
            0x522D90 => {
                fl_a = (((self.m.r8(esp.wrapping_add(4)) as u32) & 1) & 0xFF); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esi, (0x664580));
                if fl_a == 0 { pc = 0x522DA9; continue; }
                pc = 0x522DA0;
                continue;
            }
            0x522DA0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522DA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x522DA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522D90, 0x522DA6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x522DA9;
                continue;
            }
            0x522DA9 => {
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

    /// WA 0x522db0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522db0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522DB0, 0);
        let mut pc = 0x522DB0u32;
        loop {
            match pc {
            0x522DB0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A270; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                self.m.w32(esi, (0x6645F8));
                self.m.w32(esi.wrapping_add(0x3018), (ebx));
                self.m.w32(esi.wrapping_add(0x312C), (ebx));
                eax = 1;
                edi = esi.wrapping_add(0x3130);
                ecx = 0xFF;
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x352C), (0xFFFFFFFF));
                self.m.w32(esi.wrapping_add(0x309C), (eax));
                self.m.w32(esi.wrapping_add(0x30A0), (eax));
                self.m.w32(esi.wrapping_add(0x30A4), (eax));
                self.m.w32(esi.wrapping_add(0x30A8), (eax));
                self.m.w32(esi.wrapping_add(0x30AC), (eax));
                self.m.w32(esi.wrapping_add(0x30B0), (eax));
                self.m.w32(esi.wrapping_add(0x30B4), (eax));
                self.m.w32(esi.wrapping_add(0x30B8), (eax));
                self.m.w32(esi.wrapping_add(0x30BC), (eax));
                self.m.w32(esi.wrapping_add(0x30C0), (eax));
                self.m.w32(esi.wrapping_add(0x30C4), (eax));
                self.m.w32(esi.wrapping_add(0x30C8), (eax));
                self.m.w32(esi.wrapping_add(0x30CC), (eax));
                self.m.w32(esi.wrapping_add(0x30D0), (eax));
                self.m.w32(esi.wrapping_add(0x30D4), (eax));
                self.m.w32(esi.wrapping_add(0x30D8), (eax));
                self.m.w32(esi.wrapping_add(0x30DC), (eax));
                self.m.w32(esi.wrapping_add(0x30E0), (eax));
                self.m.w32(esi.wrapping_add(0x30E4), (eax));
                self.m.w32(esi.wrapping_add(0x30E8), (eax));
                self.m.w32(esi.wrapping_add(0x30EC), (eax));
                self.m.w32(esi.wrapping_add(0x30F0), (eax));
                self.m.w32(esi.wrapping_add(0x30F4), (eax));
                self.m.w32(esi.wrapping_add(0x30F8), (eax));
                self.m.w32(esi.wrapping_add(0x30FC), (eax));
                self.m.w32(esi.wrapping_add(0x3100), (eax));
                self.m.w32(esi.wrapping_add(0x3104), (eax));
                self.m.w32(esi.wrapping_add(0x3108), (eax));
                self.m.w32(esi.wrapping_add(0x310C), (eax));
                self.m.w32(esi.wrapping_add(0x3110), (eax));
                self.m.w32(esi.wrapping_add(0x3114), (eax));
                self.m.w32(esi.wrapping_add(0x3118), (eax));
                eax = esi.wrapping_add(0x1008);
                ecx = 0x400;
                pc = 0x522ED0;
                continue;
            }
            0x522ED0 => {
                self.m.w32(eax.wrapping_sub(0x1000), (ebx));
                self.m.w32(eax, (ebx));
                self.m.w32(eax.wrapping_add(0x1000), (ebx));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x522ED0; continue; }
                pc = 0x522EE6;
                continue;
            }
            0x522EE6 => {
                { let v = 0x28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x3530), (ebx));
                self.m.w32(esi.wrapping_add(0x311C), (ebx));
                self.m.w32(esi.wrapping_add(0x3534), (ebx));
                self.m.w32(esi.wrapping_add(0x3120), (ebx));
                self.m.w32(esi.wrapping_add(0x3538), (ebx));
                self.m.w32(esi.wrapping_add(0x3124), (ebx));
                self.m.w32(esi.wrapping_add(0x353C), (ebx));
                self.m.w32(esi.wrapping_add(0x3128), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522F1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x522F1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522DB0, 0x522F1D);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (ecx));
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(esp.wrapping_add(0xC), (eax));
                fl_a = eax; fl_b = ebx;
                self.m.w8(esp.wrapping_add(0x18), (1) as u8);
                if fl_a == fl_b { pc = 0x522F40; continue; }
                pc = 0x522F34;
                continue;
            }
            0x522F34 => {
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522F3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa860(&mut r) { self.gen_bt.push(0x522F3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522DB0, 0x522F3B);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x522F43;
                continue;
            }
            0x522F40 => {
                self.m.w32(esi.wrapping_add(4), (ebx));
                pc = 0x522F43;
                continue;
            }
            0x522F43 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x522f60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522f60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522F60, 0);
        let mut pc = 0x522F60u32;
        loop {
            match pc {
            0x522F60 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x609ED8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(8), (esi));
                self.m.w32(esi, (0x6645F8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522F92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_522ff0(&mut r) { self.gen_bt.push(0x522F92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522F60, 0x522F92);
                edi = 1;
                pc = 0x522F97;
                continue;
            }
            0x522F97 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522F9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5230f0(&mut r) { self.gen_bt.push(0x522F9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522F60, 0x522F9C);
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 0x400;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522F97; continue; }
                pc = 0x522FA7;
                continue;
            }
            0x522FA7 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522FAD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523070(&mut r) { self.gen_bt.push(0x522FAD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522F60, 0x522FAD);
                edi = 1;
                pc = 0x522FB2;
                continue;
            }
            0x522FB2 => {
                fl_a = edi; fl_b = 1;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522FBD; continue; }
                pc = 0x522FB7;
                continue;
            }
            0x522FB7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522FBD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523290(&mut r) { self.gen_bt.push(0x522FBD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522F60, 0x522FBD);
                pc = 0x522FBD;
                continue;
            }
            0x522FBD => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                fl_a = edi; fl_b = 4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x522FB2; continue; }
                pc = 0x522FC5;
                continue;
            }
            0x522FC5 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x522FD4; continue; }
                pc = 0x522FCC;
                continue;
            }
            0x522FCC => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x522FD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x522FD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522F60, 0x522FD4);
                pc = 0x522FD4;
                continue;
            }
            0x522FD4 => {
                ecx = self.m.r32(esp.wrapping_add(0xC));
                self.m.w32(esi, (0x664580));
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

    /// WA 0x522ff0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_522ff0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x522FF0, 0);
        let mut pc = 0x522FF0u32;
        loop {
            match pc {
            0x522FF0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 1;
                edi = ebp.wrapping_add(0x30A0);
                pc = 0x523003;
                continue;
            }
            0x523003 => {
                eax = ebx.wrapping_sub(1);
                fl_a = eax; fl_b = 0x1E;
                if fl_a > fl_b { pc = 0x523057; continue; }
                pc = 0x52300B;
                continue;
            }
            0x52300B => {
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a == fl_b { pc = 0x523057; continue; }
                pc = 0x523010;
                continue;
            }
            0x523010 => {
                ecx = self.m.r32(edi.wrapping_sub(0x80));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530), v); }
                fl_a = self.m.r32(ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530)); fl_b = addo;
                esi = self.m.r32(edi);
                fl_a = esi & esi; fl_b = 0;
                eax = ebp.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530);
                if fl_a == 0 { pc = 0x523051; continue; }
                pc = 0x523028;
                continue;
            }
            0x523028 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x523038; continue; }
                pc = 0x52302F;
                continue;
            }
            0x52302F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523035);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x523035); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522FF0, 0x523035);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x523038;
                continue;
            }
            0x523038 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x523048; continue; }
                pc = 0x52303F;
                continue;
            }
            0x52303F => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523045);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x523045); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522FF0, 0x523045);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x523048;
                continue;
            }
            0x523048 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52304E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x52304E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x522FF0, 0x52304E);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x523051;
                continue;
            }
            0x523051 => {
                self.m.w32(edi, (0));
                pc = 0x523057;
                continue;
            }
            0x523057 => {
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = ebx; fl_b = 0x20;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x523003; continue; }
                pc = 0x523062;
                continue;
            }
            0x523062 => {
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

    /// WA 0x523070 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523070(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523070, 0);
        let mut pc = 0x523070u32;
        loop {
            match pc {
            0x523070 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0x3018)); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x5230B3; continue; }
                pc = 0x523080;
                continue;
            }
            0x523080 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx.wrapping_add(0x3008);
                pc = 0x523087;
                continue;
            }
            0x523087 => {
                ecx = self.m.r32(edi);
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x523095; continue; }
                pc = 0x52308D;
                continue;
            }
            0x52308D => {
                eax = self.m.r32(ecx);
                edx = self.m.r32(eax);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523095);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x523095); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523070, 0x523095);
                pc = 0x523095;
                continue;
            }
            0x523095 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                let addo = 4;
                edi = edi.wrapping_add(4);
                fl_a = edi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(ebx.wrapping_add(0x3018));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x523087; continue; }
                pc = 0x5230A3;
                continue;
            }
            0x5230A3 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x3018), (0));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5230B3 => {
                self.m.w32(ebx.wrapping_add(0x3018), (esi));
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

    /// WA 0x5230c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5230c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5230C0, 0);
        let mut pc = 0x5230C0u32;
        loop {
            match pc {
            0x5230C0 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5230D0; continue; }
                pc = 0x5230C7;
                continue;
            }
            0x5230C7 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5230CD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5230CD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5230C0, 0x5230CD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5230D0;
                continue;
            }
            0x5230D0 => {
                eax = self.m.r32(esi.wrapping_add(0x18));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5230E0; continue; }
                pc = 0x5230D7;
                continue;
            }
            0x5230D7 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5230DD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5230DD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5230C0, 0x5230DD);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5230E0;
                continue;
            }
            0x5230E0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5230E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5230E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5230C0, 0x5230E6);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                eax = esi;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5230f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5230f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5230F0, 0);
        let mut pc = 0x5230F0u32;
        loop {
            match pc {
            0x5230F0 => {
                eax = edi.wrapping_sub(1);
                fl_a = eax; fl_b = 0x3FE;
                if fl_a > fl_b { pc = 0x523159; continue; }
                pc = 0x5230FA;
                continue;
            }
            0x5230FA => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x80));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523107);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x523107); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5230F0, 0x523107);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x523159; continue; }
                pc = 0x52310B;
                continue;
            }
            0x52310B => {
                ecx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x1008));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x52312B; continue; }
                pc = 0x523116;
                continue;
            }
            0x523116 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52311E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52311E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5230F0, 0x52311E);
                self.m.w32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x1008), (0));
                pc = 0x523140;
                continue;
            }
            0x52312B => {
                fl_a = self.m.r32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x2008)); fl_b = 0;
                if fl_a == fl_b { pc = 0x523159; continue; }
                pc = 0x523135;
                continue;
            }
            0x523135 => {
                self.m.w32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(0x2008), (0));
                pc = 0x523140;
                continue;
            }
            0x523140 => {
                ecx = self.m.r32(esi.wrapping_add(edi.wrapping_mul(4)).wrapping_add(8));
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530)).wrapping_add(0xFFFFFFFF)); self.m.w32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530), v); }
                fl_a = self.m.r32(esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530)); fl_b = addo;
                eax = esi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530);
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523159 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523160 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523160(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523160, 0);
        let mut pc = 0x523160u32;
        loop {
            match pc {
            0x523160 => {
                eax = self.m.r32(esp.wrapping_add(4));
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1008)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52317D; continue; }
                pc = 0x52316E;
                continue;
            }
            0x52316E => {
                fl_a = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2008)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52317D; continue; }
                pc = 0x523178;
                continue;
            }
            0x523178 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52317D => {
                eax = 1;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523190 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523190(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523190, 0);
        let mut pc = 0x523190u32;
        loop {
            match pc {
            0x523190 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = ebx.wrapping_add(0x312C);
                pc = 0x5231A1;
                continue;
            }
            0x5231A1 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5231A3;
                continue;
            }
            0x5231A3 => {
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x5231C3; continue; }
                pc = 0x5231A7;
                continue;
            }
            0x5231A7 => {
                eax = self.m.r32(edx);
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                let addo = 4;
                edx = edx.wrapping_add(4);
                fl_a = edx; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5231A1; continue; }
                pc = 0x5231B3;
                continue;
            }
            0x5231B3 => {
                let addo = 1;
                esi = esi.wrapping_add(1);
                fl_a = esi; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x5231A3; continue; }
                pc = 0x5231BA;
                continue;
            }
            0x5231BA => {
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
            0x5231C3 => {
                edx = ecx;
                fl_a = edx; fl_b = edi;
                edx = edx.wrapping_sub(edi);
                fl_a = edx; fl_b = ecx;
                if fl_a >= fl_b { pc = 0x5231D8; continue; }
                pc = 0x5231CB;
                continue;
            }
            0x5231CB => {
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edi = ebx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x312C);
                eax = 0;
                fl_a = 0; fl_b = 0;
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                pc = 0x5231D8;
                continue;
            }
            0x5231D8 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = edx;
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

    /// WA 0x5231e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5231e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5231E0, 0);
        let mut pc = 0x5231E0u32;
        loop {
            match pc {
            0x5231E0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ecx = eax.wrapping_sub(1);
                fl_a = ecx; fl_b = 2;
                if fl_a > fl_b { pc = 0x52325B; continue; }
                pc = 0x5231EF;
                continue;
            }
            0x5231EF => {
                fl_a = self.m.r32(edi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x311C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52325B; continue; }
                pc = 0x5231F9;
                continue;
            }
            0x5231F9 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x14));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523208);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523190(&mut r) { self.gen_bt.push(0x523208); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5231E0, 0x523208);
                { let v = 0x72C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523214);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x523214); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5231E0, 0x523214);
                { let v = 0x70C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523223);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x523223); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5231E0, 0x523223);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x523237; continue; }
                pc = 0x52322A;
                continue;
            }
            0x52322A => {
                edx = ebx.wrapping_add(ebp.wrapping_mul(1)).wrapping_sub(1);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523235);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541170(&mut r) { self.gen_bt.push(0x523235); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5231E0, 0x523235);
                pc = 0x523239;
                continue;
            }
            0x523237 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x523239;
                continue;
            }
            0x523239 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x311C), (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x3530), (0));
                eax = 1;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52325B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523270 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523270(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523270, 0);
        let mut pc = 0x523270u32;
        loop {
            match pc {
            0x523270 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = eax.wrapping_sub(1);
                fl_a = edx; fl_b = 2;
                if fl_a > fl_b { pc = 0x523286; continue; }
                pc = 0x52327C;
                continue;
            }
            0x52327C => {
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x311C));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523286 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523290 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523290(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523290, 0);
        let mut pc = 0x523290u32;
        loop {
            match pc {
            0x523290 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                fl_a = ebx; fl_b = 4;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5232A0; continue; }
                pc = 0x52329A;
                continue;
            }
            0x52329A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5232A0 => {
                ecx = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x311C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x52329A; continue; }
                pc = 0x5232AB;
                continue;
            }
            0x5232AB => {
                fl_a = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x3530)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52329A; continue; }
                pc = 0x5232B5;
                continue;
            }
            0x5232B5 => {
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
                if fl_a >= fl_b { pc = 0x5232D9; continue; }
                pc = 0x5232C7;
                continue;
            }
            0x5232C7 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x312C);
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = 1;
                while ecx != 0 { self.m.w32(edi, eax); edi = edi.wrapping_add(4); ecx -= 1; }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5232D9;
                continue;
            }
            0x5232D9 => {
                eax = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x311C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5232ED; continue; }
                pc = 0x5232E4;
                continue;
            }
            0x5232E4 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5232EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5232EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523290, 0x5232EA);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x5232ED;
                continue;
            }
            0x5232ED => {
                self.m.w32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x311C), (0));
                eax = 1;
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

    /// WA 0x523310 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523310(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523310, 0);
        let mut pc = 0x523310u32;
        loop {
            match pc {
            0x523310 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                eax = ebx.wrapping_sub(1);
                fl_a = eax; fl_b = 2;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a > fl_b { pc = 0x52332A; continue; }
                pc = 0x523320;
                continue;
            }
            0x523320 => {
                fl_a = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x311C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x523331; continue; }
                pc = 0x52332A;
                continue;
            }
            0x52332A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523331 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x17C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52333C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x52333C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523310, 0x52333C);
                { let v = 0x15C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52334B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x52334B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523310, 0x52334B);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x52335E; continue; }
                pc = 0x523352;
                continue;
            }
            0x523352 => {
                eax = self.m.r32(edi.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52335A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9450(&mut r) { self.gen_bt.push(0x52335A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523310, 0x52335A);
                esi = eax;
                pc = 0x523360;
                continue;
            }
            0x52335E => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x523360;
                continue;
            }
            0x523360 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x311C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x34));
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523383);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f95a0(&mut r) { self.gen_bt.push(0x523383); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523310, 0x523383);
                ecx = eax;
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if fl_a != 0 { pc = 0x5233A4; continue; }
                pc = 0x52338D;
                continue;
            }
            0x52338D => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x52339B; continue; }
                pc = 0x523391;
                continue;
            }
            0x523391 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52339B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x52339B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523310, 0x52339B);
                pc = 0x52339B;
                continue;
            }
            0x52339B => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x1C);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5233A4 => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                fl_a = edx & edx; fl_b = 0;
                eax = 1;
                if (fl_a as i32) <= 0 { pc = 0x5233DA; continue; }
                pc = 0x5233B1;
                continue;
            }
            0x5233B1 => {
                ecx = edi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(8);
                pc = 0x5233C0;
                continue;
            }
            0x5233C0 => {
                self.m.w32(ecx.wrapping_add(0x2000), (esi));
                self.m.w32(ecx, (ebx));
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x3530)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x3530), v); }
                fl_a = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x3530)); fl_b = addo;
                let addo = 4;
                ecx = ecx.wrapping_add(4);
                fl_a = ecx; fl_b = addo;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                if fl_a != fl_b { pc = 0x5233C0; continue; }
                pc = 0x5233D6;
                continue;
            }
            0x5233D6 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x5233DA;
                continue;
            }
            0x5233DA => {
                edx = self.m.r32(edi.wrapping_add(0x3018));
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x3008), (esi));
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x3018)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x3018), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x3018)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ecx;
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

    /// WA 0x523400 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523400, 0);
        let mut pc = 0x523400u32;
        loop {
            match pc {
            0x523400 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ebp & 0x800000; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a == 0 { pc = 0x52341A; continue; }
                pc = 0x523410;
                continue;
            }
            0x523410 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52341A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x10));
                eax = ebx.wrapping_sub(1);
                fl_a = eax; fl_b = 2;
                if fl_a > fl_b { pc = 0x5234ED; continue; }
                pc = 0x52342B;
                continue;
            }
            0x52342B => {
                fl_a = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x311C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5234ED; continue; }
                pc = 0x523439;
                continue;
            }
            0x523439 => {
                ecx = ebp.wrapping_sub(1);
                fl_a = ecx; fl_b = 0x3FE;
                if fl_a > fl_b { pc = 0x5234ED; continue; }
                pc = 0x523448;
                continue;
            }
            0x523448 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x80));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523455);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x523455); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523400, 0x523455);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5234ED; continue; }
                pc = 0x52345D;
                continue;
            }
            0x52345D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax.wrapping_add(0x70);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523466);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x523466); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523400, 0x523466);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x523476; continue; }
                pc = 0x52346A;
                continue;
            }
            0x52346A => {
                ecx = self.m.r32(esi.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523472);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faa30(&mut r) { self.gen_bt.push(0x523472); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523400, 0x523472);
                edi = eax;
                pc = 0x523478;
                continue;
            }
            0x523476 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x523478;
                continue;
            }
            0x523478 => {
                ecx = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x311C));
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52348E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faaf0(&mut r) { self.gen_bt.push(0x52348E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523400, 0x52348E);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5234A9; continue; }
                pc = 0x523492;
                continue;
            }
            0x523492 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5234A0; continue; }
                pc = 0x523496;
                continue;
            }
            0x523496 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx);
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5234A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5234A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523400, 0x5234A0);
                pc = 0x5234A0;
                continue;
            }
            0x5234A0 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5234A9 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x1008), (edi));
                self.m.w32(esi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(8), (ebx));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x3530)).wrapping_add(1)); self.m.w32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x3530), v); }
                fl_a = self.m.r32(esi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x3530)); fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5234E1; continue; }
                pc = 0x5234C4;
                continue;
            }
            0x5234C4 => {
                fl_a = (((eax & 0xFFFF) & (eax & 0xFFFF)) & 0xFFFF); fl_b = 0;
                esi = self.m.r32(esi.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x1008));
                if fl_a == 0 { pc = 0x5234DA; continue; }
                pc = 0x5234D0;
                continue;
            }
            0x5234D0 => {
                fl_a = (((self.m.r16(esi.wrapping_add(0x16)) as u32)) & 0xFFFF); fl_b = (((eax & 0xFFFF)) & 0xFFFF);
                if fl_a <= fl_b { pc = 0x5234DA; continue; }
                pc = 0x5234D6;
                continue;
            }
            0x5234D6 => {
                self.m.w16(esi.wrapping_add(0x16), ((eax & 0xFFFF)) as u16);
                pc = 0x5234DA;
                continue;
            }
            0x5234DA => {
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                self.m.w16(esi.wrapping_add(0x18), ((eax & 0xFFFF)) as u16);
                pc = 0x5234E1;
                continue;
            }
            0x5234E1 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5234ED => {
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523500 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523500(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523500, 0);
        let mut pc = 0x523500u32;
        loop {
            match pc {
            0x523500 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = eax.wrapping_sub(1);
                fl_a = edx; fl_b = 0x3FE;
                if fl_a > fl_b { pc = 0x52355B; continue; }
                pc = 0x52350F;
                continue;
            }
            0x52350F => {
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1008));
                fl_a = edx & edx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x523533; continue; }
                pc = 0x52351B;
                continue;
            }
            0x52351B => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52352F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faec0(&mut r) { self.gen_bt.push(0x52352F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523500, 0x52352F);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523533 => {
                ecx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2008));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x523555; continue; }
                pc = 0x52353E;
                continue;
            }
            0x52353E => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                esi = self.m.r32(esp.wrapping_add(0x14));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523551);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f98c0(&mut r) { self.gen_bt.push(0x523551); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523500, 0x523551);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523555 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52355B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523560 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523560(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523560, 0);
        let mut pc = 0x523560u32;
        loop {
            match pc {
            0x523560 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                eax = ebp.wrapping_sub(1);
                fl_a = eax; fl_b = 2;
                ebx = ecx;
                if fl_a > fl_b { pc = 0x52357A; continue; }
                pc = 0x523570;
                continue;
            }
            0x523570 => {
                fl_a = self.m.r32(ebx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x311C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x523581; continue; }
                pc = 0x52357A;
                continue;
            }
            0x52357A => {
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523581 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0x14));
                ecx = esi.wrapping_sub(1);
                fl_a = ecx; fl_b = 0x1E;
                if fl_a > fl_b { pc = 0x52360C; continue; }
                pc = 0x52358E;
                continue;
            }
            0x52358E => {
                fl_a = self.m.r32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x309C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x52360C; continue; }
                pc = 0x523598;
                continue;
            }
            0x523598 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x1C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5235A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53e910(&mut r) { self.gen_bt.push(0x5235A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523560, 0x5235A3);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5235BB; continue; }
                pc = 0x5235A9;
                continue;
            }
            0x5235A9 => {
                self.m.w16(eax, ((edi & 0xFFFF)) as u16);
                self.m.w16(eax.wrapping_add(4), ((edi & 0xFFFF)) as u16);
                self.m.w32(eax.wrapping_add(8), (edi));
                self.m.w32(eax.wrapping_add(0x18), (edi));
                self.m.w32(eax.wrapping_add(0x14), (edi));
                edi = eax;
                pc = 0x5235BB;
                continue;
            }
            0x5235BB => {
                edx = self.m.r32(esp.wrapping_add(0x20));
                eax = self.m.r32(ebx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x311C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5235D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9940(&mut r) { self.gen_bt.push(0x5235D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523560, 0x5235D3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5235EB; continue; }
                pc = 0x5235D7;
                continue;
            }
            0x5235D7 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5235E2; continue; }
                pc = 0x5235DB;
                continue;
            }
            0x5235DB => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5235E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5230c0(&mut r) { self.gen_bt.push(0x5235E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523560, 0x5235E2);
                pc = 0x5235E2;
                continue;
            }
            0x5235E2 => {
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
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5235EB => {
                self.m.w32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x309C), (edi));
                self.m.w32(ebx.wrapping_add(esi.wrapping_mul(4)).wrapping_add(0x301C), (ebp));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x3530)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x3530), v); }
                fl_a = self.m.r32(ebx.wrapping_add(ebp.wrapping_mul(4)).wrapping_add(0x3530)); fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52360C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523620 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523620(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523620, 0);
        let mut pc = 0x523620u32;
        loop {
            match pc {
            0x523620 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                eax = ebx.wrapping_sub(1);
                fl_a = eax; fl_b = 0x1E;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                if fl_a > fl_b { pc = 0x523685; continue; }
                pc = 0x523630;
                continue;
            }
            0x523630 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x309C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x523644; continue; }
                pc = 0x52363C;
                continue;
            }
            0x52363C => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523644 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x3120));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523658);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541200(&mut r) { self.gen_bt.push(0x523658); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523620, 0x523658);
                edx = self.m.r32(esp.wrapping_add(0x10));
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(edi.wrapping_add(ebx.wrapping_mul(4)).wrapping_add(0x301C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(edi.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x311C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52367A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9ad0(&mut r) { self.gen_bt.push(0x52367A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523620, 0x52367A);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 1;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523685 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = 0;
                fl_a = 0; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x18);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523690 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523690(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523690, 0);
        let mut pc = 0x523690u32;
        loop {
            match pc {
            0x523690 => {
                eax = self.m.r32(esp.wrapping_add(8));
                edx = self.m.r32(esp.wrapping_add(4));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x309C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5236A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9f20(&mut r) { self.gen_bt.push(0x5236A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523690, 0x5236A6);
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

    /// WA 0x5236b0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5236b0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5236B0, 0);
        let mut pc = 0x5236B0u32;
        loop {
            match pc {
            0x5236B0 => {
                edx = self.m.r32(esp.wrapping_add(4));
                eax = edx;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edx.wrapping_sub(1);
                eax = eax & 0xFFFF0000;
                fl_a = eax; fl_b = 0;
                fl_a = esi; fl_b = 0x1E;
                if fl_a > fl_b { pc = 0x5236FE; continue; }
                pc = 0x5236CA;
                continue;
            }
            0x5236CA => {
                esi = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x309C));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5236FE; continue; }
                pc = 0x5236D5;
                continue;
            }
            0x5236D5 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x30));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5236FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa4e0(&mut r) { self.gen_bt.push(0x5236FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5236B0, 0x5236FA);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5236FE => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x20);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523710 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523710(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523710, 0);
        let mut pc = 0x523710u32;
        loop {
            match pc {
            0x523710 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = eax.wrapping_sub(1);
                fl_a = edx; fl_b = 0x1E;
                if fl_a > fl_b { pc = 0x523742; continue; }
                pc = 0x52371C;
                continue;
            }
            0x52371C => {
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x309C));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x523742; continue; }
                pc = 0x523727;
                continue;
            }
            0x523727 => {
                eax = self.m.r32(esp.wrapping_add(0x10));
                ecx = self.m.r32(esp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52373A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa720(&mut r) { self.gen_bt.push(0x52373A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523710, 0x52373A);
                eax = 1;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523742 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523750 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523750(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523750, 0);
        let mut pc = 0x523750u32;
        loop {
            match pc {
            0x523750 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = eax.wrapping_sub(1);
                fl_a = edx; fl_b = 0x1E;
                if fl_a > fl_b { pc = 0x52377E; continue; }
                pc = 0x52375C;
                continue;
            }
            0x52375C => {
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x309C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x52377E; continue; }
                pc = 0x523767;
                continue;
            }
            0x523767 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((self.m.r8(esp.wrapping_add(0x10)) as u32)) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x52377A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa780(&mut r) { self.gen_bt.push(0x52377A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523750, 0x52377A);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52377E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523790 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523790(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523790, 0);
        let mut pc = 0x523790u32;
        loop {
            match pc {
            0x523790 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = eax.wrapping_sub(1);
                fl_a = edx; fl_b = 0x1E;
                if fl_a > fl_b { pc = 0x5237B9; continue; }
                pc = 0x52379C;
                continue;
            }
            0x52379C => {
                eax = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x309C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5237B9; continue; }
                pc = 0x5237A7;
                continue;
            }
            0x5237A7 => {
                edx = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5237B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fa7d0(&mut r) { self.gen_bt.push(0x5237B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523790, 0x5237B5);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5237B9 => {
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

    /// WA 0x5237c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5237c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5237C0, 0);
        let mut pc = 0x5237C0u32;
        loop {
            match pc {
            0x5237C0 => {
                eax = self.m.r32(esp.wrapping_add(4));
                edx = eax.wrapping_sub(1);
                fl_a = edx; fl_b = 0x3FE;
                if fl_a > fl_b { pc = 0x52384B; continue; }
                pc = 0x5237CF;
                continue;
            }
            0x5237CF => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x1008));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x52380A; continue; }
                pc = 0x5237DB;
                continue;
            }
            0x5237DB => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x38));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523806);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fad30(&mut r) { self.gen_bt.push(0x523806); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5237C0, 0x523806);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52380A => {
                esi = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x2008));
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x523845; continue; }
                pc = 0x523815;
                continue;
            }
            0x523815 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x24));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523841);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f9710(&mut r) { self.gen_bt.push(0x523841); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5237C0, 0x523841);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523845 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52384B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(0x28);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523850 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523850(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523850, 0);
        let mut pc = 0x523850u32;
        loop {
            match pc {
            0x523850 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esi = esi & 0xD0000;
                fl_a = esi; fl_b = 0;
                fl_a = eax & 0x100000; fl_b = 0;
                if fl_a == 0 { pc = 0x523866; continue; }
                pc = 0x523860;
                continue;
            }
            0x523860 => {
                esi = esi | 0x800000;
                fl_a = esi; fl_b = 0;
                pc = 0x523866;
                continue;
            }
            0x523866 => {
                fl_a = eax & 0x200000; fl_b = 0;
                if fl_a == 0 { pc = 0x523873; continue; }
                pc = 0x52386D;
                continue;
            }
            0x52386D => {
                esi = esi | 0x1000000;
                fl_a = esi; fl_b = 0;
                pc = 0x523873;
                continue;
            }
            0x523873 => {
                fl_a = eax & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x523880; continue; }
                pc = 0x52387A;
                continue;
            }
            0x52387A => {
                esi = esi | 0x4000000;
                fl_a = esi; fl_b = 0;
                pc = 0x523880;
                continue;
            }
            0x523880 => {
                fl_a = eax & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x5238B9; continue; }
                pc = 0x523887;
                continue;
            }
            0x523887 => {
                ecx = self.m.r32(0x6A7F04);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5238AA; continue; }
                pc = 0x523898;
                continue;
            }
            0x523898 => {
                fl_a = ecx; fl_b = eax;
                if fl_a == fl_b { pc = 0x5238AE; continue; }
                pc = 0x52389C;
                continue;
            }
            0x52389C => {
                ecx = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x6A7F0C));
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x523898; continue; }
                pc = 0x5238AA;
                continue;
            }
            0x5238AA => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5238AE => {
                eax = self.m.r32(edx.wrapping_mul(8).wrapping_add(0x6A7F00));
                eax = eax | esi;
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5238B9 => {
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x2AD;
                if fl_a >= fl_b { pc = 0x5238AA; continue; }
                pc = 0x5238C5;
                continue;
            }
            0x5238C5 => {
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A7448));
                eax = eax | esi;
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

    /// WA 0x5238e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5238e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5238E0, 0);
        let mut pc = 0x5238E0u32;
        loop {
            match pc {
            0x5238E0 => {
                ecx = eax;
                ecx = ecx & 0xD0000;
                fl_a = ecx; fl_b = 0;
                fl_a = eax & 0x800000; fl_b = 0;
                if fl_a == 0 { pc = 0x5238F5; continue; }
                pc = 0x5238EF;
                continue;
            }
            0x5238EF => {
                ecx = ecx | 0x100000;
                fl_a = ecx; fl_b = 0;
                pc = 0x5238F5;
                continue;
            }
            0x5238F5 => {
                fl_a = eax & 0x1000000; fl_b = 0;
                if fl_a == 0 { pc = 0x523902; continue; }
                pc = 0x5238FC;
                continue;
            }
            0x5238FC => {
                ecx = ecx | 0x200000;
                fl_a = ecx; fl_b = 0;
                pc = 0x523902;
                continue;
            }
            0x523902 => {
                fl_a = eax & 0x4000000; fl_b = 0;
                if fl_a == 0 { pc = 0x52390F; continue; }
                pc = 0x523909;
                continue;
            }
            0x523909 => {
                ecx = ecx | 0x400000;
                fl_a = ecx; fl_b = 0;
                pc = 0x52390F;
                continue;
            }
            0x52390F => {
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x351;
                if fl_a >= fl_b { pc = 0x52392A; continue; }
                pc = 0x52391B;
                continue;
            }
            0x52391B => {
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A82C8));
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52392A => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523930, 0);
        let mut pc = 0x523930u32;
        loop {
            match pc {
            0x523930 => {
                ecx = eax;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ecx = ecx & 0xFFFF0000;
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0x2AD;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x52394A; continue; }
                pc = 0x523944;
                continue;
            }
            0x523944 => {
                fl_a = eax; fl_b = 0x41;
                eax = eax.wrapping_sub(0x41);
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x52394A => {
                fl_a = eax; fl_b = 0x26C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x523954; continue; }
                pc = 0x523951;
                continue;
            }
            0x523951 => {
                let addo = 0xD;
                eax = eax.wrapping_add(0xD);
                fl_a = eax; fl_b = addo;
                pc = 0x523954;
                continue;
            }
            0x523954 => {
                eax = eax | ecx;
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523960 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523960(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523960, 0);
        let mut pc = 0x523960u32;
        loop {
            match pc {
            0x523960 => {
                fl_a = esp; fl_b = 0x24;
                esp = esp.wrapping_sub(0x24);
                eax = self.m.r32(0x7739D4);
                ecx = self.m.r32(eax);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = 0x774590;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                self.m.w32(esp.wrapping_add(0x10), (esi));
                self.m.w32(esp.wrapping_add(0x14), (0));
                pc = 0x523992;
                continue;
            }
            0x523992 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                ecx = 0x7748A0;
                pc = 0x5239A0;
                continue;
            }
            0x5239A0 => {
                eax = self.m.r32(esi.wrapping_sub(0x18));
                eax = eax.wrapping_mul(self.m.r32(ecx.wrapping_sub(8)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                eax = self.m.r32(esi.wrapping_sub(0xC));
                eax = eax.wrapping_mul(self.m.r32(ecx.wrapping_sub(4)));
                ebp = edx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                ebp = ebp.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                eax = eax.wrapping_mul(self.m.r32(ecx.wrapping_add(4)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                eax = self.m.r32(ecx);
                ebp = ebp.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                eax = eax.wrapping_mul(self.m.r32(esi));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                let addo = eax;
                ebx = ebx.wrapping_add(eax);
                fl_a = ebx; fl_b = addo;
                ebp = ebp.wrapping_add(edx).wrapping_add((fl_a < fl_b) as u32);
                let addo = ebx;
                edi = edi.wrapping_add(ebx);
                fl_a = edi; fl_b = addo;
                { let v = (self.m.r32(esp.wrapping_add(0x2C)).wrapping_add(ebp).wrapping_add((fl_a < fl_b) as u32)); self.m.w32(esp.wrapping_add(0x2C), v); }
                let addo = 0x10;
                ecx = ecx.wrapping_add(0x10);
                fl_a = ecx; fl_b = addo;
                let addo = 0x30;
                esi = esi.wrapping_add(0x30);
                fl_a = esi; fl_b = addo;
                fl_a = ecx; fl_b = 0x7749A0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x5239A0; continue; }
                pc = 0x5239E2;
                continue;
            }
            0x5239E2 => {
                eax = self.m.r32(esp.wrapping_add(0x2C));
                ebx = self.m.r32(esp.wrapping_add(0x14));
                esi = (self.m.r16(esp.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x18)) as u32);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x100; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5239FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db650(&mut r) { self.gen_bt.push(0x5239FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523960, 0x5239FD);
                let addo = eax;
                esi = esi.wrapping_add(eax);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0xFF00;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x523A0E; continue; }
                pc = 0x523A07;
                continue;
            }
            0x523A07 => {
                esi = 0xFF00;
                pc = 0x523A14;
                continue;
            }
            0x523A0E => {
                fl_a = esi & esi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x523A14; continue; }
                pc = 0x523A12;
                continue;
            }
            0x523A12 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x523A14;
                continue;
            }
            0x523A14 => {
                self.m.w16(esp.wrapping_add(ebx.wrapping_mul(1)).wrapping_add(0x20), ((esi & 0xFFFF)) as u16);
                esi = self.m.r32(esp.wrapping_add(0x10));
                let addo = 4;
                esi = esi.wrapping_add(4);
                fl_a = esi; fl_b = addo;
                let addo = 2;
                ebx = ebx.wrapping_add(2);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = 0x77459C;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x523992; continue; }
                pc = 0x523A37;
                continue;
            }
            0x523A37 => {
                edx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(0x774884);
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523A51);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541420(&mut r) { self.gen_bt.push(0x523A51); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523960, 0x523A51);
                ecx = self.m.r32(0x774894);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                self.m.w8(ecx, ((eax & 0xFF)) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523A63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541230(&mut r) { self.gen_bt.push(0x523A63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523960, 0x523A63);
                { let v = 0x2F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x774584; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x774578; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523A77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d3f30(&mut r) { self.gen_bt.push(0x523A77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523960, 0x523A77);
                eax = (self.m.r16(esp.wrapping_add(0x34)) as u32);
                edx = (self.m.r16(esp.wrapping_add(0x24)) as u32);
                ecx = (self.m.r16(esp.wrapping_add(0x26)) as u32);
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = (self.m.r16(esp.wrapping_add(0x28)) as u32);
                self.m.w32(0x77486C, (edx));
                edx = (self.m.r16(esp.wrapping_add(0x36)) as u32);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x774870, (ecx));
                ecx = (self.m.r16(esp.wrapping_add(0x28)) as u32);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(0x774874, (eax));
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x24;
                esp = esp.wrapping_add(0x24);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523ac0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523ac0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523AC0, 0);
        let mut pc = 0x523AC0u32;
        loop {
            match pc {
            0x523AC0 => {
                eax = self.m.r32(0x7A0874);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523AE7; continue; }
                pc = 0x523AC9;
                continue;
            }
            0x523AC9 => {
                fl_a = eax; fl_b = self.m.r32(0x77431C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523AE7; continue; }
                pc = 0x523AD1;
                continue;
            }
            0x523AD1 => {
                eax = self.m.r32(0x7A0878);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523AE7; continue; }
                pc = 0x523ADA;
                continue;
            }
            0x523ADA => {
                fl_a = eax; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523AE7; continue; }
                pc = 0x523AE2;
                continue;
            }
            0x523AE2 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523AE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523960(&mut r) { self.gen_bt.push(0x523AE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523AC0, 0x523AE7);
                pc = 0x523AE7;
                continue;
            }
            0x523AE7 => {
                eax = self.m.r32(esp.wrapping_add(4));
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x523B97; continue; }
                pc = 0x523AF7;
                continue;
            }
            0x523AF7 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x523B9C));
                continue;
            }
            0x523AFE => {
                fl_a = self.m.r32(0x7739D4); fl_b = 8;
                { let v = (self.m.r32(0x7739D4).wrapping_sub(8)); self.m.w32(0x7739D4, v); }
                eax = 1;
                fl_a = self.m.r32(0x7A0874); fl_b = eax;
                { let v = (self.m.r32(0x7A0874).wrapping_sub(eax)); self.m.w32(0x7A0874, v); }
                fl_a = self.m.r32(0x774894); fl_b = eax;
                { let v = (self.m.r32(0x774894).wrapping_sub(eax)); self.m.w32(0x774894, v); }
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523B19 => {
                let addo = 8;
                { let v = (self.m.r32(0x7739D4).wrapping_add(8)); self.m.w32(0x7739D4, v); }
                fl_a = self.m.r32(0x7739D4); fl_b = addo;
                eax = 1;
                let addo = eax;
                { let v = (self.m.r32(0x7A0874).wrapping_add(eax)); self.m.w32(0x7A0874, v); }
                fl_a = self.m.r32(0x7A0874); fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(0x774894).wrapping_add(eax)); self.m.w32(0x774894, v); }
                fl_a = self.m.r32(0x774894); fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523B34 => {
                eax = self.m.r32(0x774998);
                ecx = self.m.r32(0x7739D4);
                fl_a = self.m.r32(0x7A0878); fl_b = 1;
                { let v = (self.m.r32(0x7A0878).wrapping_sub(1)); self.m.w32(0x7A0878, v); }
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                edx = ecx.wrapping_add(eax.wrapping_mul(8));
                eax = self.m.r32(0x774880);
                fl_a = self.m.r32(0x774894); fl_b = eax;
                { let v = (self.m.r32(0x774894).wrapping_sub(eax)); self.m.w32(0x774894, v); }
                self.m.w32(0x7739D4, (edx));
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523B68 => {
                eax = self.m.r32(0x774998);
                ecx = self.m.r32(0x7739D4);
                let addo = 1;
                { let v = (self.m.r32(0x7A0878).wrapping_add(1)); self.m.w32(0x7A0878, v); }
                fl_a = self.m.r32(0x7A0878); fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = ecx.wrapping_add(eax.wrapping_mul(8));
                eax = self.m.r32(0x774880);
                let addo = eax;
                { let v = (self.m.r32(0x774894).wrapping_add(eax)); self.m.w32(0x774894, v); }
                fl_a = self.m.r32(0x774894); fl_b = addo;
                self.m.w32(0x7739D4, (edx));
                pc = 0x523B97;
                continue;
            }
            0x523B97 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523bb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523bb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523BB0, 0);
        let mut pc = 0x523BB0u32;
        loop {
            match pc {
            0x523BB0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0xC));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                ebx = 1;
                fl_a = edi; fl_b = ebx;
                ebp = 8;
                if fl_a == fl_b { pc = 0x523D52; continue; }
                pc = 0x523BCF;
                continue;
            }
            0x523BCF => {
                esi = edi.wrapping_sub(1);
                pc = 0x523BD2;
                continue;
            }
            0x523BD2 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x523E64; continue; }
                pc = 0x523BDE;
                continue;
            }
            0x523BDE => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x523E6C));
                continue;
            }
            0x523BE5 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523BEC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523BEC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523BEC);
                eax = self.m.r32(0x7A0874);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523C13; continue; }
                pc = 0x523BF5;
                continue;
            }
            0x523BF5 => {
                fl_a = eax; fl_b = self.m.r32(0x77431C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523C13; continue; }
                pc = 0x523BFD;
                continue;
            }
            0x523BFD => {
                eax = self.m.r32(0x7A0878);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523C13; continue; }
                pc = 0x523C06;
                continue;
            }
            0x523C06 => {
                fl_a = eax; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523C13; continue; }
                pc = 0x523C0E;
                continue;
            }
            0x523C0E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523960(&mut r) { self.gen_bt.push(0x523C13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C13);
                pc = 0x523C13;
                continue;
            }
            0x523C13 => {
                let addo = ebx;
                { let v = (self.m.r32(0x7A0874).wrapping_add(ebx)); self.m.w32(0x7A0874, v); }
                fl_a = self.m.r32(0x7A0874); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(0x7739D4).wrapping_add(ebp)); self.m.w32(0x7739D4, v); }
                fl_a = self.m.r32(0x7739D4); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(0x774894).wrapping_add(ebx)); self.m.w32(0x774894, v); }
                fl_a = self.m.r32(0x774894); fl_b = addo;
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523C2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C2D);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523C34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C34);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523C3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C3C);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523C43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C43);
                eax = 3;
                pc = 0x523D46;
                continue;
            }
            0x523C4D => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523C55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C55);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C5C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523C5C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C5C);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523C64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C64);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523C6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C6A);
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523C72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C72);
                eax = self.m.r32(0x7A0874);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523C99; continue; }
                pc = 0x523C7B;
                continue;
            }
            0x523C7B => {
                fl_a = eax; fl_b = self.m.r32(0x77431C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523C99; continue; }
                pc = 0x523C83;
                continue;
            }
            0x523C83 => {
                eax = self.m.r32(0x7A0878);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523C99; continue; }
                pc = 0x523C8C;
                continue;
            }
            0x523C8C => {
                fl_a = eax; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523C99; continue; }
                pc = 0x523C94;
                continue;
            }
            0x523C94 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523C99);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523960(&mut r) { self.gen_bt.push(0x523C99); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523C99);
                pc = 0x523C99;
                continue;
            }
            0x523C99 => {
                let addo = ebx;
                { let v = (self.m.r32(0x7A0874).wrapping_add(ebx)); self.m.w32(0x7A0874, v); }
                fl_a = self.m.r32(0x7A0874); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(0x7739D4).wrapping_add(ebp)); self.m.w32(0x7739D4, v); }
                fl_a = self.m.r32(0x7739D4); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(0x774894).wrapping_add(ebx)); self.m.w32(0x774894, v); }
                fl_a = self.m.r32(0x774894); fl_b = addo;
                eax = ebx;
                pc = 0x523D46;
                continue;
            }
            0x523CB2 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523CBA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523CBA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523CBA);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523CC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523CC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523CC1);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523CC8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523CC8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523CC8);
                eax = self.m.r32(0x7A0874);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523CEF; continue; }
                pc = 0x523CD1;
                continue;
            }
            0x523CD1 => {
                fl_a = eax; fl_b = self.m.r32(0x77431C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523CEF; continue; }
                pc = 0x523CD9;
                continue;
            }
            0x523CD9 => {
                eax = self.m.r32(0x7A0878);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523CEF; continue; }
                pc = 0x523CE2;
                continue;
            }
            0x523CE2 => {
                fl_a = eax; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523CEF; continue; }
                pc = 0x523CEA;
                continue;
            }
            0x523CEA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523CEF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523960(&mut r) { self.gen_bt.push(0x523CEF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523CEF);
                pc = 0x523CEF;
                continue;
            }
            0x523CEF => {
                let addo = ebx;
                { let v = (self.m.r32(0x7A0874).wrapping_add(ebx)); self.m.w32(0x7A0874, v); }
                fl_a = self.m.r32(0x7A0874); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(0x7739D4).wrapping_add(ebp)); self.m.w32(0x7739D4, v); }
                fl_a = self.m.r32(0x7739D4); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(0x774894).wrapping_add(ebx)); self.m.w32(0x774894, v); }
                fl_a = self.m.r32(0x774894); fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523D08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D08);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D0E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523D0E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D0E);
                eax = 4;
                pc = 0x523D46;
                continue;
            }
            0x523D15 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D1D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523D1D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D1D);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D23);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523D23); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D23);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D2B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523D2B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D2B);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523D32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D32);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x523D3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D3A);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523D41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D41);
                eax = 2;
                pc = 0x523D46;
                continue;
            }
            0x523D46 => {
                fl_a = edi; fl_b = ebx;
                edi = edi.wrapping_sub(ebx);
                fl_a = esi; fl_b = ebx;
                esi = esi.wrapping_sub(ebx);
                fl_a = edi; fl_b = ebx;
                if fl_a != fl_b { pc = 0x523BD2; continue; }
                pc = 0x523D52;
                continue;
            }
            0x523D52 => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x523E64; continue; }
                pc = 0x523D5E;
                continue;
            }
            0x523D5E => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x523E7C));
                continue;
            }
            0x523D65 => {
                eax = self.m.r32(0x7A0874);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523D8C; continue; }
                pc = 0x523D6E;
                continue;
            }
            0x523D6E => {
                fl_a = eax; fl_b = self.m.r32(0x77431C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523D8C; continue; }
                pc = 0x523D76;
                continue;
            }
            0x523D76 => {
                eax = self.m.r32(0x7A0878);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523D8C; continue; }
                pc = 0x523D7F;
                continue;
            }
            0x523D7F => {
                fl_a = eax; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523D8C; continue; }
                pc = 0x523D87;
                continue;
            }
            0x523D87 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523D8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523960(&mut r) { self.gen_bt.push(0x523D8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523D8C);
                pc = 0x523D8C;
                continue;
            }
            0x523D8C => {
                let addo = ebx;
                { let v = (self.m.r32(0x7A0874).wrapping_add(ebx)); self.m.w32(0x7A0874, v); }
                fl_a = self.m.r32(0x7A0874); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(0x7739D4).wrapping_add(ebp)); self.m.w32(0x7739D4, v); }
                fl_a = self.m.r32(0x7739D4); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(0x774894).wrapping_add(ebx)); self.m.w32(0x774894, v); }
                fl_a = self.m.r32(0x774894); fl_b = addo;
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523DA5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523DA5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523DA5);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523DAC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523DAC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523DAC);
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523DB4 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523DBB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523DBB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523DBB);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523DC1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523DC1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523DC1);
                eax = self.m.r32(0x7A0874);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523DE8; continue; }
                pc = 0x523DCA;
                continue;
            }
            0x523DCA => {
                fl_a = eax; fl_b = self.m.r32(0x77431C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523DE8; continue; }
                pc = 0x523DD2;
                continue;
            }
            0x523DD2 => {
                eax = self.m.r32(0x7A0878);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523DE8; continue; }
                pc = 0x523DDB;
                continue;
            }
            0x523DDB => {
                fl_a = eax; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523DE8; continue; }
                pc = 0x523DE3;
                continue;
            }
            0x523DE3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523DE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523960(&mut r) { self.gen_bt.push(0x523DE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523DE8);
                pc = 0x523DE8;
                continue;
            }
            0x523DE8 => {
                let addo = ebx;
                { let v = (self.m.r32(0x7A0874).wrapping_add(ebx)); self.m.w32(0x7A0874, v); }
                fl_a = self.m.r32(0x7A0874); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(0x7739D4).wrapping_add(ebp)); self.m.w32(0x7739D4, v); }
                fl_a = self.m.r32(0x7739D4); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(0x774894).wrapping_add(ebx)); self.m.w32(0x774894, v); }
                fl_a = self.m.r32(0x774894); fl_b = addo;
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523E02 => {
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523E09);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523E09); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523E09);
                eax = self.m.r32(0x7A0874);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523E30; continue; }
                pc = 0x523E12;
                continue;
            }
            0x523E12 => {
                fl_a = eax; fl_b = self.m.r32(0x77431C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523E30; continue; }
                pc = 0x523E1A;
                continue;
            }
            0x523E1A => {
                eax = self.m.r32(0x7A0878);
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x523E30; continue; }
                pc = 0x523E23;
                continue;
            }
            0x523E23 => {
                fl_a = eax; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523E30; continue; }
                pc = 0x523E2B;
                continue;
            }
            0x523E2B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523E30);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523960(&mut r) { self.gen_bt.push(0x523E30); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523E30);
                pc = 0x523E30;
                continue;
            }
            0x523E30 => {
                let addo = ebx;
                { let v = (self.m.r32(0x7A0874).wrapping_add(ebx)); self.m.w32(0x7A0874, v); }
                fl_a = self.m.r32(0x7A0874); fl_b = addo;
                let addo = ebp;
                { let v = (self.m.r32(0x7739D4).wrapping_add(ebp)); self.m.w32(0x7739D4, v); }
                fl_a = self.m.r32(0x7739D4); fl_b = addo;
                let addo = ebx;
                { let v = (self.m.r32(0x774894).wrapping_add(ebx)); self.m.w32(0x774894, v); }
                fl_a = self.m.r32(0x774894); fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523E48);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523E48); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523E48);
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x523E50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523E56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523E56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523E56);
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523E5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523E5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523E5D);
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523E64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523ac0(&mut r) { self.gen_bt.push(0x523E64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523BB0, 0x523E64);
                pc = 0x523E64;
                continue;
            }
            0x523E64 => {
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
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x523e90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_523e90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x523E90, 0);
        let mut pc = 0x523E90u32;
        loop {
            match pc {
            0x523E90 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(esp.wrapping_add(0x20));
                ecx = self.m.r32(eax.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x77431C, (ecx));
                edx = self.m.r32(eax.wrapping_add(0xC));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x774888, (edx));
                self.m.w32(0x774878, (0x40));
                ecx = self.m.r32(eax);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x77488C, (ecx));
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(0x774998, (edx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523EE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x523EE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x523EE4);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x2C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523EF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x523EF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x523EF4);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x30), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                if fl_a == fl_b { pc = 0x523F1F; continue; }
                pc = 0x523F03;
                continue;
            }
            0x523F03 => {
                eax = self.m.r32(0x77431C);
                edi = self.m.r32(0x774888);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx.wrapping_add(8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523F17);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4f6370(&mut r) { self.gen_bt.push(0x523F17); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x523F17);
                self.m.w32(esi, (0x664144));
                ebx = esi;
                pc = 0x523F1F;
                continue;
            }
            0x523F1F => {
                self.m.w32(esp.wrapping_add(0x28), (0xFFFFFFFF));
                ecx = self.m.r32(ebx.wrapping_add(0xC));
                ebp = self.m.r32(0x77431C);
                self.m.w32(0x77487C, (ecx));
                edx = self.m.r32(ebx.wrapping_add(8));
                ecx = self.m.r32(esp.wrapping_add(0x34));
                self.m.w32(0x774890, (edx));
                eax = self.m.r32(ebx.wrapping_add(0x10));
                self.m.w32(0x774880, (eax));
                eax = self.m.r32(0x774888);
                fl_a = ebp; fl_b = eax;
                self.m.w32(0x774884, (ecx));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523F60; continue; }
                pc = 0x523F5A;
                continue;
            }
            0x523F5A => {
                self.m.w32(esp.wrapping_add(0x30), (ebp));
                pc = 0x523F66;
                continue;
            }
            0x523F60 => {
                ebp = eax;
                self.m.w32(esp.wrapping_add(0x30), (eax));
                pc = 0x523F66;
                continue;
            }
            0x523F66 => {
                { let v = (self.m.r32(esp.wrapping_add(0x30)) as i32 as f64); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523F6F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606390(&mut r) { self.gen_bt.push(0x523F6F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x523F6F);
                { let v = (self.fpu[self.fpu.len() - 1 - 0]).to_bits(); let a = esp.wrapping_add(0x14); self.m.w32(a, v as u32); self.m.w32(a.wrapping_add(4), (v >> 32) as u32); }
                self.fpu.pop();
                { let v = ({ let a = 0x6796B0; f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }); self.fpu.push(v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523F7E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_606390(&mut r) { self.gen_bt.push(0x523F7E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x523F7E);
                { let v = ({ let a = esp.wrapping_add(0x14); f64::from_bits((self.m.r32(a) as u64) | ((self.m.r32(a.wrapping_add(4)) as u64) << 32)) }) / self.fpu[self.fpu.len() - 1 - 0]; let n = self.fpu.len(); self.fpu[n - 1] = v; }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523F87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5db560(&mut r) { self.gen_bt.push(0x523F87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x523F87);
                edi = eax;
                edx = 1;
                ecx = edi;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = ebp;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x523F99; continue; }
                pc = 0x523F96;
                continue;
            }
            0x523F96 => {
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                pc = 0x523F99;
                continue;
            }
            0x523F99 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x523FA0;
                continue;
            }
            0x523FA0 => {
                ecx = eax.wrapping_add(1);
                self.m.w32(eax.wrapping_mul(4).wrapping_add(0x774898), (ecx));
                eax = ecx;
                fl_a = eax; fl_b = 0x40;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x523FA0; continue; }
                pc = 0x523FB1;
                continue;
            }
            0x523FB1 => {
                { let v = 0x300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x774578; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x523FC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x523FC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x523FC2);
                esi = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = self.m.r32(0x774888); fl_b = esi;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x524053; continue; }
                pc = 0x523FD3;
                continue;
            }
            0x523FD3 => {
                eax = self.m.r32(0x774998);
                ecx = self.m.r32(0x77488C);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 7;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                fl_c = (((eax as i32) >> (3 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (3 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(esi);
                edx = ecx.wrapping_add(eax.wrapping_mul(8));
                eax = self.m.r32(0x774880);
                eax = eax.wrapping_mul(esi);
                let addo = self.m.r32(0x774890);
                eax = eax.wrapping_add(self.m.r32(0x774890));
                fl_a = eax; fl_b = addo;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(0x774894, (eax));
                eax = esi;
                self.m.w32(0x7739D4, (edx));
                self.m.w32(0x7A0874, (ecx));
                self.m.w32(0x7A0878, (eax));
                if (fl_a as i32) <= 0 { pc = 0x524030; continue; }
                pc = 0x524019;
                continue;
            }
            0x524019 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524021);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523bb0(&mut r) { self.gen_bt.push(0x524021); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x524021);
                ecx = self.m.r32(0x7A0874);
                fl_a = ecx & ecx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x524049; continue; }
                pc = 0x52402B;
                continue;
            }
            0x52402B => {
                eax = self.m.r32(0x7A0878);
                pc = 0x524030;
                continue;
            }
            0x524030 => {
                fl_a = ecx; fl_b = self.m.r32(0x77431C);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524049; continue; }
                pc = 0x524038;
                continue;
            }
            0x524038 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x524049; continue; }
                pc = 0x52403C;
                continue;
            }
            0x52403C => {
                fl_a = eax; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x524049; continue; }
                pc = 0x524044;
                continue;
            }
            0x524044 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x524049);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523960(&mut r) { self.gen_bt.push(0x524049); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x523E90, 0x524049);
                pc = 0x524049;
                continue;
            }
            0x524049 => {
                let addo = ebp;
                esi = esi.wrapping_add(ebp);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = self.m.r32(0x774888);
                if (fl_a as i32) < (fl_b as i32) { pc = 0x523FD3; continue; }
                pc = 0x524053;
                continue;
            }
            0x524053 => {
                ecx = self.m.r32(esp.wrapping_add(0x20));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebx;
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

}
