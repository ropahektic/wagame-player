//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x508330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508330, 0);
        let mut pc = 0x508330u32;
        loop {
            match pc {
            0x508330 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508338);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5086f0(&mut r) { self.gen_bt.push(0x508338); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508330, 0x508338);
                fl_a = (((self.m.r8(esp.wrapping_add(8)) as u32) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x508348; continue; }
                pc = 0x50833F;
                continue;
            }
            0x50833F => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508345);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x508345); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508330, 0x508345);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x508348;
                continue;
            }
            0x508348 => {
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

    /// WA 0x508350 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508350(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508350, 0);
        let mut pc = 0x508350u32;
        loop {
            match pc {
            0x508350 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508377);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff080(&mut r) { self.gen_bt.push(0x508377); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508350, 0x508377);
                self.m.w32(esp.wrapping_add(0x10), (0));
                eax = self.m.r32(edi.wrapping_add(0x2C));
                self.m.w32(edi, (0x664438));
                let addo = 7;
                { let v = (self.m.r32(eax.wrapping_add(0x72A4)).wrapping_add(7)); self.m.w32(eax.wrapping_add(0x72A4), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72A4)); fl_b = addo;
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                ecx = self.m.r32(esi);
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                let addo = 3;
                eax = eax.wrapping_add(3);
                fl_a = eax; fl_b = addo;
                eax = eax & 0xFFFFFFFC;
                fl_a = eax; fl_b = 0;
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1E;
                edx = edi.wrapping_add(0xFC);
                self.m.w32(esi.wrapping_add(0xC), (eax));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5083D5; continue; }
                pc = 0x5083BD;
                continue;
            }
            0x5083BD => {
                { let v = 0x2D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5083C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5083C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508350, 0x5083C9);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x2D0;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x2D0)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x5083EB;
                continue;
            }
            0x5083D5 => {
                { let v = 0x2D8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5083E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5dc530(&mut r) { self.gen_bt.push(0x5083E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508350, 0x5083E1);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                let addo = 0x2D8;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(0x2D8)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                pc = 0x5083EB;
                continue;
            }
            0x5083EB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5083F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5089d0(&mut r) { self.gen_bt.push(0x5083F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508350, 0x5083F0);
                ecx = self.m.r32(esp.wrapping_add(8));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x508410 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508410(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508410, 0);
        let mut pc = 0x508410u32;
        loop {
            match pc {
            0x508410 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x18;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508424);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508424); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508424);
                eax = self.m.r32(ebx.wrapping_add(0x18));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50842C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x50842C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x50842C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508434);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x508434); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508434);
                eax = ebx.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508442);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508442); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508442);
                eax = self.m.r32(ebx.wrapping_add(0x20));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50844A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x50844A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x50844A);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508452);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x508452); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508452);
                ecx = ebx.wrapping_add(0x24);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x3C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508460);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508460); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508460);
                eax = self.m.r32(ebx.wrapping_add(0x5C));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x508558; continue; }
                pc = 0x50846C;
                continue;
            }
            0x50846C => {
                fl_a = eax; fl_b = 2;
                eax = eax.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x5084EC; continue; }
                pc = 0x508471;
                continue;
            }
            0x508471 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x50848A; continue; }
                pc = 0x508476;
                continue;
            }
            0x508476 => {
                let addo = 0x60;
                ebx = ebx.wrapping_add(0x60);
                fl_a = ebx; fl_b = addo;
                edi = 0x48;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508484);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508484); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508484);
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
            0x50848A => {
                edx = ebx.wrapping_add(0x60);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508498);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508498); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508498);
                eax = self.m.r32(ebx.wrapping_add(0x6C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x5084A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084A0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x5084A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084A8);
                eax = self.m.r32(ebx.wrapping_add(0x70));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x5084B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084B0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x5084B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084B8);
                eax = self.m.r32(ebx.wrapping_add(0x74));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x5084C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084C0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x5084C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084C8);
                eax = self.m.r32(ebx.wrapping_add(0x78));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084D0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x5084D0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084D0);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x5084D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084D8);
                let addo = 0x7C;
                ebx = ebx.wrapping_add(0x7C);
                fl_a = ebx; fl_b = addo;
                edi = 0x2C;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084E6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5084E6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084E6);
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
            0x5084EC => {
                eax = ebx.wrapping_add(0x60);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x34;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5084FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5084FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5084FA);
                eax = self.m.r32(ebx.wrapping_add(0x94));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508505);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x508505); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508505);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50850D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x50850D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x50850D);
                eax = self.m.r32(ebx.wrapping_add(0x98));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508518);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x508518); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508518);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508520);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x508520); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508520);
                eax = self.m.r32(ebx.wrapping_add(0x9C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50852B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x50852B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x50852B);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508533);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x508533); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508533);
                ecx = ebx.wrapping_add(0xA0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508544);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508544); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508544);
                let addo = 0xA8;
                ebx = ebx.wrapping_add(0xA8);
                fl_a = ebx; fl_b = addo;
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508552);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508552); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508552);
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
            0x508558 => {
                edx = ebx.wrapping_add(0x60);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 4;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508566);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508566); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508566);
                eax = self.m.r32(ebx.wrapping_add(0x64));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50856E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x50856E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x50856E);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508576);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x508576); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508576);
                eax = ebx.wrapping_add(0x68);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50857F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50857F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x50857F);
                eax = self.m.r32(ebx.wrapping_add(0x6C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508587);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_523850(&mut r) { self.gen_bt.push(0x508587); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x508587);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50858F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460b0(&mut r) { self.gen_bt.push(0x50858F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x50858F);
                ecx = ebx.wrapping_add(0x70);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x18;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50859D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50859D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x50859D);
                let addo = 0x88;
                ebx = ebx.wrapping_add(0x88);
                fl_a = ebx; fl_b = addo;
                edi = 0x20;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5085AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5085AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508410, 0x5085AE);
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

    /// WA 0x5085c0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5085c0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5085C0, 0);
        let mut pc = 0x5085C0u32;
        loop {
            match pc {
            0x5085C0 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5085D5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5085D5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5085C0, 0x5085D5);
                eax = ebx.wrapping_add(0xC);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5085E0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508410(&mut r) { self.gen_bt.push(0x5085E0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5085C0, 0x5085E0);
                ebp = ebx.wrapping_add(0xB4);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 8;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5085F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5085F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5085C0, 0x5085F1);
                ebp = self.m.r32(ebp);
                fl_a = ebp; fl_b = 1;
                ebp = ebp.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x508616; continue; }
                pc = 0x5085F9;
                continue;
            }
            0x5085F9 => {
                fl_a = ebp; fl_b = 2;
                ebp = ebp.wrapping_sub(2);
                if fl_a == fl_b { pc = 0x508616; continue; }
                pc = 0x5085FE;
                continue;
            }
            0x5085FE => {
                let addo = 0xBC;
                ebx = ebx.wrapping_add(0xBC);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0xBC;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50860F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x50860F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5085C0, 0x50860F);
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
            0x508616 => {
                ecx = ebx.wrapping_add(0xBC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x14;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508627);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508627); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5085C0, 0x508627);
                let addo = 0xD0;
                ebx = ebx.wrapping_add(0xD0);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508635);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508410(&mut r) { self.gen_bt.push(0x508635); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5085C0, 0x508635);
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

    /// WA 0x508640 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508640(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508640, 0);
        let mut pc = 0x508640u32;
        loop {
            match pc {
            0x508640 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50864F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff1c0(&mut r) { self.gen_bt.push(0x50864F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508640, 0x50864F);
                eax = self.m.r32(esi);
                ecx = self.m.r32(esi.wrapping_add(0xC));
                self.m.w8(eax.wrapping_add(ecx.wrapping_mul(1)), (0xB) as u8);
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0xC)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0xC));
                self.m.w32(esi.wrapping_add(8), (eax));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x1E;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5086C6; continue; }
                pc = 0x508673;
                continue;
            }
            0x508673 => {
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5086BF; continue; }
                pc = 0x508678;
                continue;
            }
            0x508678 => {
                ecx = ebx.wrapping_add(0xFC);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = 0x60;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508689);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x508689); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508640, 0x508689);
                edx = ebx.wrapping_add(0x15C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508697);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5085c0(&mut r) { self.gen_bt.push(0x508697); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508640, 0x508697);
                eax = ebx.wrapping_add(0x2D4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5086A5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508410(&mut r) { self.gen_bt.push(0x5086A5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508640, 0x5086A5);
                let addo = 0x37C;
                ebx = ebx.wrapping_add(0x37C);
                fl_a = ebx; fl_b = addo;
                edi = 0x50;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5086B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5086B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508640, 0x5086B6);
                eax = edi.wrapping_sub(0x4F);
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
            0x5086BF => {
                edi = 0x2D0;
                pc = 0x5086CB;
                continue;
            }
            0x5086C6 => {
                edi = 0x2D8;
                pc = 0x5086CB;
                continue;
            }
            0x5086CB => {
                let addo = 0xFC;
                ebx = ebx.wrapping_add(0xFC);
                fl_a = ebx; fl_b = addo;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5086D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5460f0(&mut r) { self.gen_bt.push(0x5086D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508640, 0x5086D7);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5086f0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5086f0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5086F0, 0);
        let mut pc = 0x5086F0u32;
        loop {
            match pc {
            0x5086F0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B76B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                self.m.w32(esp.wrapping_add(4), (esi));
                self.m.w32(esi, (0x664438));
                self.m.w32(esp.wrapping_add(0x418), (0));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0xFFFFFFF9;
                { let v = (self.m.r32(eax.wrapping_add(0x72A4)).wrapping_add(0xFFFFFFF9)); self.m.w32(eax.wrapping_add(0x72A4), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x72A4)); fl_b = addo;
                let addo = 0x4628;
                eax = eax.wrapping_add(0x4628);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x130));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x508765; continue; }
                pc = 0x50873C;
                continue;
            }
            0x50873C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50874B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50874B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x50874B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x508765; continue; }
                pc = 0x50874F;
                continue;
            }
            0x50874F => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4E; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508765);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x508765); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x508765);
                pc = 0x508765;
                continue;
            }
            0x508765 => {
                eax = self.m.r32(esi.wrapping_add(0x12C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi.wrapping_add(0x2C));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508779);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541860(&mut r) { self.gen_bt.push(0x508779); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x508779);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50877E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508c10(&mut r) { self.gen_bt.push(0x50877E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x50877E);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508783);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508970(&mut r) { self.gen_bt.push(0x508783); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x508783);
                fl_a = self.m.r32(esi.wrapping_add(0x3A8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5087BB; continue; }
                pc = 0x50878C;
                continue;
            }
            0x50878C => {
                ecx = self.m.r32(esi.wrapping_add(0x130));
                self.m.w32(esp.wrapping_add(8), (ecx));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5087A1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5087A1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x5087A1);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5087BB; continue; }
                pc = 0x5087A5;
                continue;
            }
            0x5087A5 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x53; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5087BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5087BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x5087BB);
                pc = 0x5087BB;
                continue;
            }
            0x5087BB => {
                fl_a = self.m.r32(esi.wrapping_add(0x394)); fl_b = 1;
                if fl_a != fl_b { pc = 0x5087CB; continue; }
                pc = 0x5087C4;
                continue;
            }
            0x5087C4 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5087CB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50b020(&mut r) { self.gen_bt.push(0x5087CB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x5087CB);
                pc = 0x5087CB;
                continue;
            }
            0x5087CB => {
                fl_a = self.m.r32(esi.wrapping_add(0x394)); fl_b = 2;
                if fl_a != fl_b { pc = 0x508803; continue; }
                pc = 0x5087D4;
                continue;
            }
            0x5087D4 => {
                eax = self.m.r32(esi.wrapping_add(0x130));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5087E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5087E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x5087E9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x508803; continue; }
                pc = 0x5087ED;
                continue;
            }
            0x5087ED => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508803);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x508803); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x508803);
                pc = 0x508803;
                continue;
            }
            0x508803 => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x508877; continue; }
                pc = 0x50880F;
                continue;
            }
            0x50880F => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x3D8));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x508843; continue; }
                pc = 0x50881A;
                continue;
            }
            0x50881A => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x50882A; continue; }
                pc = 0x508821;
                continue;
            }
            0x508821 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50882A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50882A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x50882A);
                pc = 0x50882A;
                continue;
            }
            0x50882A => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x50883A; continue; }
                pc = 0x508831;
                continue;
            }
            0x508831 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50883A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50883A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x50883A);
                pc = 0x50883A;
                continue;
            }
            0x50883A => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508840);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x508840); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x508840);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x508843;
                continue;
            }
            0x508843 => {
                edi = self.m.r32(esi.wrapping_add(0x3DC));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x508876; continue; }
                pc = 0x50884D;
                continue;
            }
            0x50884D => {
                ecx = self.m.r32(edi.wrapping_add(0xC));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x50885D; continue; }
                pc = 0x508854;
                continue;
            }
            0x508854 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50885D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50885D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x50885D);
                pc = 0x50885D;
                continue;
            }
            0x50885D => {
                ecx = self.m.r32(edi.wrapping_add(0x10));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x50886D; continue; }
                pc = 0x508864;
                continue;
            }
            0x508864 => {
                edx = self.m.r32(ecx);
                eax = self.m.r32(edx.wrapping_add(0xC));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50886D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50886D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x50886D);
                pc = 0x50886D;
                continue;
            }
            0x50886D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508873);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x508873); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x508873);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                pc = 0x508876;
                continue;
            }
            0x508876 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x508877;
                continue;
            }
            0x508877 => {
                ecx = esi;
                self.m.w32(esp.wrapping_add(0x418), (0xFFFFFFFF));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508889);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fef30(&mut r) { self.gen_bt.push(0x508889); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5086F0, 0x508889);
                ecx = self.m.r32(esp.wrapping_add(0x410));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x418;
                esp = esp.wrapping_add(0x418);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5088a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5088a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5088A0, 0);
        let mut pc = 0x5088A0u32;
        loop {
            match pc {
            0x5088A0 => {
                eax = self.m.r32(eax.wrapping_add(0x3E0));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x5088C1; continue; }
                pc = 0x5088AA;
                continue;
            }
            0x5088AA => {
                fl_a = eax & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5088C1; continue; }
                pc = 0x5088B1;
                continue;
            }
            0x5088B1 => {
                eax = eax & 0xFFFEFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x7F;
                if fl_a >= fl_b { pc = 0x5088C1; continue; }
                pc = 0x5088BB;
                continue;
            }
            0x5088BB => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5088C1 => {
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

    /// WA 0x5088d0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5088d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5088D0, 0);
        let mut pc = 0x5088D0u32;
        loop {
            match pc {
            0x5088D0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0x3E0));
                eax = ecx;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x5088F2; continue; }
                pc = 0x5088E1;
                continue;
            }
            0x5088E1 => {
                fl_a = eax & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x5088F2; continue; }
                pc = 0x5088E8;
                continue;
            }
            0x5088E8 => {
                eax = eax & 0xFFFEFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x7F;
                if fl_a < fl_b { pc = 0x508924; continue; }
                pc = 0x5088F2;
                continue;
            }
            0x5088F2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x508916; continue; }
                pc = 0x5088FB;
                continue;
            }
            0x5088FB => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x50890D; continue; }
                pc = 0x5088FF;
                continue;
            }
            0x5088FF => {
                eax = self.m.r32(esi.wrapping_add(0x33C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50890D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508930(&mut r) { self.gen_bt.push(0x50890D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5088D0, 0x50890D);
                pc = 0x50890D;
                continue;
            }
            0x50890D => {
                fl_a = self.m.r32(esi.wrapping_add(0x3AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x508924; continue; }
                pc = 0x508916;
                continue;
            }
            0x508916 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3E0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x508924; continue; }
                pc = 0x50891F;
                continue;
            }
            0x50891F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508924);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508970(&mut r) { self.gen_bt.push(0x508924); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5088D0, 0x508924);
                pc = 0x508924;
                continue;
            }
            0x508924 => {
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

    /// WA 0x508930 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508930(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508930, 0);
        let mut pc = 0x508930u32;
        loop {
            match pc {
            0x508930 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50893D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508970(&mut r) { self.gen_bt.push(0x50893D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508930, 0x50893D);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508952);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x508952); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508930, 0x508952);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(edi.wrapping_add(0x3E0), (eax));
                if fl_a != fl_b { pc = 0x508965; continue; }
                pc = 0x50895D;
                continue;
            }
            0x50895D => {
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                self.m.w32(edi.wrapping_add(0x3E0), (ebx));
                pc = 0x508965;
                continue;
            }
            0x508965 => {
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

    /// WA 0x508970 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508970(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508970, 0);
        let mut pc = 0x508970u32;
        loop {
            match pc {
            0x508970 => {
                edx = self.m.r32(esi.wrapping_add(0x3E0));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x5089C1; continue; }
                pc = 0x50897A;
                continue;
            }
            0x50897A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5089B7; continue; }
                pc = 0x508983;
                continue;
            }
            0x508983 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x5089B7; continue; }
                pc = 0x508987;
                continue;
            }
            0x508987 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5089A8; continue; }
                pc = 0x50898F;
                continue;
            }
            0x50898F => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50899D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x50899D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508970, 0x50899D);
                self.m.w32(esi.wrapping_add(0x3E0), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5089A8 => {
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5089B6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5089B6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508970, 0x5089B6);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5089B7;
                continue;
            }
            0x5089B7 => {
                self.m.w32(esi.wrapping_add(0x3E0), (0));
                pc = 0x5089C1;
                continue;
            }
            0x5089C1 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// 0x5089D0 (EDI = missile): sprites and fuse sound
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5089d0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5089D0, 0);
        let mut pc = 0x5089D0u32;
        loop {
            match pc {
            0x5089D0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6D0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x2C));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x7EF8)); fl_b = ebx;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x508AB1; continue; }
                pc = 0x5089FA;
                continue;
            }
            0x5089FA => {
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508A04);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x508A04); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5089D0, 0x508A04);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508A15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x508A15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5089D0, 0x508A15);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (ebx));
                if fl_a == fl_b { pc = 0x508A46; continue; }
                pc = 0x508A24;
                continue;
            }
            0x508A24 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = ebx;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508A44);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x508A44); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5089D0, 0x508A44);
                pc = 0x508A48;
                continue;
            }
            0x508A46 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x508A48;
                continue;
            }
            0x508A48 => {
                ebp = ebp | 0xFFFFFFFF;
                fl_a = ebp; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                { let v = 0x158; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(edi.wrapping_add(0x3DC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508A5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x508A5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5089D0, 0x508A5F);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x138; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508A70);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x508A70); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5089D0, 0x508A70);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0xC), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (1));
                if fl_a == fl_b { pc = 0x508AA5; continue; }
                pc = 0x508A83;
                continue;
            }
            0x508A83 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ecx.wrapping_add(0xF380)); fl_b = ebx;
                ecx = self.m.r32(eax.wrapping_add(4));
                edx = (edx & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508AA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4faf00(&mut r) { self.gen_bt.push(0x508AA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5089D0, 0x508AA3);
                pc = 0x508AA7;
                continue;
            }
            0x508AA5 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x508AA7;
                continue;
            }
            0x508AA7 => {
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(edi.wrapping_add(0x3D8), (eax));
                pc = 0x508AB1;
                continue;
            }
            0x508AB1 => {
                ebp = self.m.r32(edi.wrapping_add(0x31C));
                fl_a = ebp; fl_b = ebx;
                self.m.w32(edi.wrapping_add(0x3E4), (ebx));
                self.m.w32(edi.wrapping_add(0x3E0), (ebx));
                if fl_a == fl_b { pc = 0x508AF6; continue; }
                pc = 0x508AC7;
                continue;
            }
            0x508AC7 => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508ACE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508c10(&mut r) { self.gen_bt.push(0x508ACE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5089D0, 0x508ACE);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508AE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x508AE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5089D0, 0x508AE3);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(edi.wrapping_add(0x3E4), (eax));
                if fl_a != fl_b { pc = 0x508AF6; continue; }
                pc = 0x508AEE;
                continue;
            }
            0x508AEE => {
                fl_a = 0; fl_b = ebp;
                ebp = 0u32.wrapping_sub(ebp);
                self.m.w32(edi.wrapping_add(0x3E4), (ebp));
                pc = 0x508AF6;
                continue;
            }
            0x508AF6 => {
                ecx = self.m.r32(edi.wrapping_add(0x13C));
                let addo = self.m.r32(edi.wrapping_add(0x138));
                ecx = ecx.wrapping_add(self.m.r32(edi.wrapping_add(0x138)));
                fl_a = ecx; fl_b = addo;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x10));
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
                let addo = self.m.r32(edi.wrapping_add(0x144));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x144)));
                fl_a = eax; fl_b = addo;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = self.m.r32(edi.wrapping_add(0x140));
                eax = eax.wrapping_add(self.m.r32(edi.wrapping_add(0x140)));
                fl_a = eax; fl_b = addo;
                self.m.w8(edi.wrapping_add(0x3D4), ((ebx & 0xFF)) as u8);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(edi.wrapping_add(0x3E8), (eax));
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

    /// WA 0x508b50 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508b50(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508B50, 0);
        let mut pc = 0x508B50u32;
        loop {
            match pc {
            0x508B50 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508B5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508c10(&mut r) { self.gen_bt.push(0x508B5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508B50, 0x508B5D);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508B72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x508B72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508B50, 0x508B72);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(edi.wrapping_add(0x3E4), (eax));
                if fl_a != fl_b { pc = 0x508B85; continue; }
                pc = 0x508B7D;
                continue;
            }
            0x508B7D => {
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                self.m.w32(edi.wrapping_add(0x3E4), (ebx));
                pc = 0x508B85;
                continue;
            }
            0x508B85 => {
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

    /// WA 0x508b90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508b90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508B90, 0);
        let mut pc = 0x508B90u32;
        loop {
            match pc {
            0x508B90 => {
                eax = self.m.r32(eax.wrapping_add(0x3E4));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x508BB1; continue; }
                pc = 0x508B9A;
                continue;
            }
            0x508B9A => {
                fl_a = eax & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x508BB1; continue; }
                pc = 0x508BA1;
                continue;
            }
            0x508BA1 => {
                eax = eax & 0xFFFEFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x7F;
                if fl_a >= fl_b { pc = 0x508BB1; continue; }
                pc = 0x508BAB;
                continue;
            }
            0x508BAB => {
                eax = 1;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x508BB1 => {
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

    /// WA 0x508bc0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508bc0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508BC0, 0);
        let mut pc = 0x508BC0u32;
        loop {
            match pc {
            0x508BC0 => {
                eax = self.m.r32(esi.wrapping_add(0x3E4));
                ecx = eax;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                if (fl_a.wrapping_sub(fl_b) as i32) < 0 { pc = 0x508BDF; continue; }
                pc = 0x508BCC;
                continue;
            }
            0x508BCC => {
                fl_a = ecx & 0x10000; fl_b = 0;
                if fl_a == 0 { pc = 0x508BDF; continue; }
                pc = 0x508BD4;
                continue;
            }
            0x508BD4 => {
                ecx = ecx & 0xFFFEFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x7F;
                if fl_a < fl_b { pc = 0x508C05; continue; }
                pc = 0x508BDF;
                continue;
            }
            0x508BDF => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x508C05; continue; }
                pc = 0x508BE3;
                continue;
            }
            0x508BE3 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508BEA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546cd0(&mut r) { self.gen_bt.push(0x508BEA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508BC0, 0x508BEA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x508C05; continue; }
                pc = 0x508BEE;
                continue;
            }
            0x508BEE => {
                edx = self.m.r32(esi.wrapping_add(0x3E4));
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508BFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546d20(&mut r) { self.gen_bt.push(0x508BFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508BC0, 0x508BFB);
                self.m.w32(esi.wrapping_add(0x3E4), (0));
                pc = 0x508C05;
                continue;
            }
            0x508C05 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x508c10 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508c10(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508C10, 0);
        let mut pc = 0x508C10u32;
        loop {
            match pc {
            0x508C10 => {
                edx = self.m.r32(esi.wrapping_add(0x3E4));
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x508C61; continue; }
                pc = 0x508C1A;
                continue;
            }
            0x508C1A => {
                eax = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x508C57; continue; }
                pc = 0x508C23;
                continue;
            }
            0x508C23 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) < 0 { pc = 0x508C57; continue; }
                pc = 0x508C27;
                continue;
            }
            0x508C27 => {
                fl_a = edx & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x508C48; continue; }
                pc = 0x508C2F;
                continue;
            }
            0x508C2F => {
                ecx = self.m.r32(eax.wrapping_add(0xC));
                edx = edx & 0xBFFFFFFF;
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508C3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546490(&mut r) { self.gen_bt.push(0x508C3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C10, 0x508C3D);
                self.m.w32(esi.wrapping_add(0x3E4), (0));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x508C48 => {
                eax = self.m.r32(eax.wrapping_add(8));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x28));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508C56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x508C56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C10, 0x508C56);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x508C57;
                continue;
            }
            0x508C57 => {
                self.m.w32(esi.wrapping_add(0x3E4), (0));
                pc = 0x508C61;
                continue;
            }
            0x508C61 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x508c70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508c70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508C70, 0);
        let mut pc = 0x508C70u32;
        loop {
            match pc {
            0x508C70 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = self.m.r32(esi.wrapping_add(0x38C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x508C81; continue; }
                pc = 0x508C7C;
                continue;
            }
            0x508C7C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508C81);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500380(&mut r) { self.gen_bt.push(0x508C81); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C70, 0x508C81);
                pc = 0x508C81;
                continue;
            }
            0x508C81 => {
                self.m.w32(esi.wrapping_add(0x38C), (0));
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

    /// WA 0x508c90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508c90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508C90, 0);
        let mut pc = 0x508C90u32;
        loop {
            match pc {
            0x508C90 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                ebp = self.m.r32(edi.wrapping_add(0x94));
                ebx = self.m.r32(edi.wrapping_add(0x90));
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                eax = ebx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = esi;
                eax = eax.wrapping_add(esi);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                let addo = eax;
                { let v = (self.m.r32(edi.wrapping_add(0x124)).wrapping_add(eax)); self.m.w32(edi.wrapping_add(0x124), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x124)); fl_b = addo;
                eax = self.m.r32(edi.wrapping_add(0x330));
                fl_a = eax; fl_b = 4;
                if fl_a != fl_b { pc = 0x508D44; continue; }
                pc = 0x508CCB;
                continue;
            }
            0x508CCB => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x30));
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x2D4)) & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x508F60; continue; }
                pc = 0x508CE5;
                continue;
            }
            0x508CE5 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3B0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x508F60; continue; }
                pc = 0x508CF2;
                continue;
            }
            0x508CF2 => {
                fl_a = self.m.r32(edi.wrapping_add(0x3AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x508D44; continue; }
                pc = 0x508CFB;
                continue;
            }
            0x508CFB => {
                eax = self.m.r32(edi.wrapping_add(0x84));
                self.m.w32(edi.wrapping_add(0x3B8), (eax));
                eax = self.m.r32(edi.wrapping_add(0x88));
                self.m.w32(edi.wrapping_add(0x3BC), (eax));
                self.m.w32(edi.wrapping_add(0x3C0), (ebx));
                self.m.w32(edi.wrapping_add(0x3C4), (ebp));
                self.m.w32(edi.wrapping_add(0x48), (1));
                self.m.w32(edi.wrapping_add(0x3B4), (0));
                self.m.w32(edi.wrapping_add(0x3AC), (0xA));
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
            0x508D44 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x30));
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x2D4)) & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x508F60; continue; }
                pc = 0x508D5E;
                continue;
            }
            0x508D5E => {
                fl_a = self.m.r32(edi.wrapping_add(0x394)); fl_b = 2;
                if fl_a == fl_b { pc = 0x508F60; continue; }
                pc = 0x508D6B;
                continue;
            }
            0x508D6B => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x508DA1; continue; }
                pc = 0x508D70;
                continue;
            }
            0x508D70 => {
                eax = self.m.r32(edi.wrapping_add(0x88));
                ecx = self.m.r32(edi.wrapping_add(0x84));
                let addo = 0x10000;
                eax = eax.wrapping_add(0x10000);
                fl_a = eax; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508D87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5018f0(&mut r) { self.gen_bt.push(0x508D87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508D87);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x508DA1; continue; }
                pc = 0x508D8B;
                continue;
            }
            0x508D8B => {
                self.m.w32(edi.wrapping_add(0x90), (eax));
                self.m.w32(edi.wrapping_add(0x94), (eax));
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
            0x508DA1 => {
                eax = self.m.r32(edi.wrapping_add(0x330));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x508DB1; continue; }
                pc = 0x508DAC;
                continue;
            }
            0x508DAC => {
                fl_a = eax; fl_b = 5;
                if fl_a != fl_b { pc = 0x508E2A; continue; }
                pc = 0x508DB1;
                continue;
            }
            0x508DB1 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                edx = 1;
                edx = edx.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = edx; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x344)) & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x508E2A; continue; }
                pc = 0x508DC4;
                continue;
            }
            0x508DC4 => {
                eax = self.m.r32(edi.wrapping_add(0x35C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x508DF7; continue; }
                pc = 0x508DCE;
                continue;
            }
            0x508DCE => {
                let addo = 0xFFFFFFFF;
                eax = eax.wrapping_add(0xFFFFFFFF);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x35C), (eax));
                if (fl_a as i32) > 0 { pc = 0x508DF7; continue; }
                pc = 0x508DDB;
                continue;
            }
            0x508DDB => {
                eax = self.m.r32(edi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                self.m.w32(edi.wrapping_add(0x3C), (0));
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508DED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x508DED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508DED);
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
            0x508DF7 => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508DFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x508DFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508DFF);
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x64;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x508E0A)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = self.m.r32(edi.wrapping_add(0x348));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x508E2A; continue; }
                pc = 0x508E14;
                continue;
            }
            0x508E14 => {
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x508E1C; continue; }
                pc = 0x508E18;
                continue;
            }
            0x508E18 => {
                fl_a = ebx; fl_b = esi;
                ebx = ebx.wrapping_sub(esi);
                pc = 0x508E1E;
                continue;
            }
            0x508E1C => {
                let addo = esi;
                ebx = ebx.wrapping_add(esi);
                fl_a = ebx; fl_b = addo;
                pc = 0x508E1E;
                continue;
            }
            0x508E1E => {
                self.m.w32(edi.wrapping_add(0x90), (ebx));
                self.m.w32(edi.wrapping_add(0x94), (ebp));
                pc = 0x508E2A;
                continue;
            }
            0x508E2A => {
                eax = self.m.r32(edi.wrapping_add(0x94));
                ebx = self.m.r32(edi.wrapping_add(0x90));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = ebx;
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
                ecx = self.m.r32(edi.wrapping_add(0x330));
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
                fl_a = ecx; fl_b = 2;
                self.m.w32(esp.wrapping_add(0x10), (ebx));
                if fl_a == fl_b { pc = 0x508E6A; continue; }
                pc = 0x508E65;
                continue;
            }
            0x508E65 => {
                fl_a = ecx; fl_b = 5;
                if fl_a != fl_b { pc = 0x508E7B; continue; }
                pc = 0x508E6A;
                continue;
            }
            0x508E6A => {
                ecx = self.m.r32(edi.wrapping_add(0x340));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x508E7B; continue; }
                pc = 0x508E74;
                continue;
            }
            0x508E74 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508E7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x508E7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508E7B);
                pc = 0x508E7B;
                continue;
            }
            0x508E7B => {
                esi = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x18));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508E8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ffed0(&mut r) { self.gen_bt.push(0x508E8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508E8C);
                eax = self.m.r32(edi.wrapping_add(0x330));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x508E9C; continue; }
                pc = 0x508E97;
                continue;
            }
            0x508E97 => {
                fl_a = eax; fl_b = 5;
                if fl_a != fl_b { pc = 0x508F09; continue; }
                pc = 0x508E9C;
                continue;
            }
            0x508E9C => {
                eax = 1;
                ecx = esi;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(edi.wrapping_add(0x344)) & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x508F09; continue; }
                pc = 0x508EAD;
                continue;
            }
            0x508EAD => {
                fl_a = self.m.r32(edi.wrapping_add(0x354)); fl_b = 0;
                if fl_a == fl_b { pc = 0x508F09; continue; }
                pc = 0x508EB6;
                continue;
            }
            0x508EB6 => {
                fl_a = self.m.r32(edi.wrapping_add(0x2EC)); fl_b = 0x40;
                ebx = self.m.r32(edi.wrapping_add(0x84));
                ebp = self.m.r32(edi.wrapping_add(0x88));
                if fl_a != fl_b { pc = 0x508ED2; continue; }
                pc = 0x508ECB;
                continue;
            }
            0x508ECB => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508ED2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_509ba0(&mut r) { self.gen_bt.push(0x508ED2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508ED2);
                pc = 0x508ED2;
                continue;
            }
            0x508ED2 => {
                ecx = self.m.r32(edi.wrapping_add(0x130));
                edx = self.m.r32(edi.wrapping_add(0x358));
                esi = self.m.r32(edi.wrapping_add(0x354));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508EEE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547cb0(&mut r) { self.gen_bt.push(0x508EEE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508EEE);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(edi.wrapping_add(0x350));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp;
                eax = ebx;
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508F01);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x508F01); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508F01);
                esi = self.m.r32(esp.wrapping_add(0x1C));
                ebx = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x508F09;
                continue;
            }
            0x508F09 => {
                fl_a = self.m.r32(edi.wrapping_add(0x330)); fl_b = 3;
                if fl_a != fl_b { pc = 0x508F7E; continue; }
                pc = 0x508F12;
                continue;
            }
            0x508F12 => {
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                let addo = self.m.r32(eax.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(eax.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx & 0xF0000000; fl_b = 0;
                self.m.w32(eax.wrapping_add(0x45EC), (ecx));
                if fl_a != 0 { pc = 0x508F7E; continue; }
                pc = 0x508F3B;
                continue;
            }
            0x508F3B => {
                fl_a = esi; fl_b = 4;
                if fl_a == fl_b { pc = 0x508F45; continue; }
                pc = 0x508F40;
                continue;
            }
            0x508F40 => {
                fl_a = esi; fl_b = 2;
                if fl_a != fl_b { pc = 0x508F7E; continue; }
                pc = 0x508F45;
                continue;
            }
            0x508F45 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ebx & ebx; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                eax = (eax & !0xFF) | ((1) & 0xFF);
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(edi.wrapping_add(0x3C8), (ecx));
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
            0x508F60 => {
                edx = self.m.r32(edi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                self.m.w32(edi.wrapping_add(0x3C), (0));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x508F72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x508F72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508C90, 0x508F72);
                self.m.w32(edi.wrapping_add(0x3A0), (ebp));
                self.m.w32(edi.wrapping_add(0x39C), (ebx));
                pc = 0x508F7E;
                continue;
            }
            0x508F7E => {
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

    /// WA 0x508f90 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_508f90(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x508F90, 0);
        let mut pc = 0x508F90u32;
        loop {
            match pc {
            0x508F90 => {
                fl_a = esp; fl_b = 0x38;
                esp = esp.wrapping_sub(0x38);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x40));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x88));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x84));
                self.m.w32(esp.wrapping_add(0x28), (0));
                ecx = self.m.r32(eax.wrapping_add(0x779C));
                fl_a = edi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x20), (edi));
                self.m.w32(esp.wrapping_add(0x24), (esi));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x508FD8; continue; }
                pc = 0x508FC4;
                continue;
            }
            0x508FC4 => {
                fl_a = edi; fl_b = self.m.r32(eax.wrapping_add(0x77A0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x508FD8; continue; }
                pc = 0x508FCC;
                continue;
            }
            0x508FCC => {
                fl_a = esi; fl_b = self.m.r32(eax.wrapping_add(0x77A4));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50918A; continue; }
                pc = 0x508FD8;
                continue;
            }
            0x508FD8 => {
                edx = self.m.r32(ebx.wrapping_add(0x12C));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x508FF8; continue; }
                pc = 0x508FE2;
                continue;
            }
            0x508FE2 => {
                edx = self.m.r32(eax.wrapping_add(0x3608));
                fl_a = edx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x508FFF; continue; }
                pc = 0x508FF0;
                continue;
            }
            0x508FF0 => {
                edx = self.m.r32(eax.wrapping_add(0x3604));
                pc = 0x508FFF;
                continue;
            }
            0x508FF8 => {
                edx = self.m.r32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x508FFF;
                continue;
            }
            0x508FFF => {
                self.m.w32(esp.wrapping_add(0x14), (edx));
                edx = self.m.r32(ebx.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x1C), (edx));
                edx = self.m.r32(ebx.wrapping_add(0x94));
                let addo = 0x300000;
                ecx = ecx.wrapping_add(0x300000);
                fl_a = ecx; fl_b = addo;
                fl_a = edi; fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                ebp = edi;
                self.m.w32(esp.wrapping_add(0x4C), (esi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509029; continue; }
                pc = 0x509027;
                continue;
            }
            0x509027 => {
                ebp = ecx;
                pc = 0x509029;
                continue;
            }
            0x509029 => {
                ecx = self.m.r32(eax.wrapping_add(0x77A0));
                let addo = 0xFFD00000;
                ecx = ecx.wrapping_add(0xFFD00000);
                fl_a = ecx; fl_b = addo;
                fl_a = ebp; fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50903B; continue; }
                pc = 0x509039;
                continue;
            }
            0x509039 => {
                ebp = ecx;
                pc = 0x50903B;
                continue;
            }
            0x50903B => {
                eax = self.m.r32(eax.wrapping_add(0x77A4));
                let addo = 0x300000;
                eax = eax.wrapping_add(0x300000);
                fl_a = eax; fl_b = addo;
                fl_a = esi; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50904E; continue; }
                pc = 0x50904A;
                continue;
            }
            0x50904A => {
                self.m.w32(esp.wrapping_add(0x4C), (eax));
                pc = 0x50904E;
                continue;
            }
            0x50904E => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50905A; continue; }
                pc = 0x509056;
                continue;
            }
            0x509056 => {
                fl_a = edx & edx; fl_b = 0;
                if fl_a == 0 { pc = 0x509076; continue; }
                pc = 0x50905A;
                continue;
            }
            0x50905A => {
                edi = edx;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509065);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x509065); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508F90, 0x509065);
                edi = self.m.r32(esp.wrapping_add(0x20));
                esi = self.m.r32(esp.wrapping_add(0x24));
                edx = 0x8000;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                pc = 0x50907A;
                continue;
            }
            0x509076 => {
                edx = self.m.r32(esp.wrapping_add(0x28));
                pc = 0x50907A;
                continue;
            }
            0x50907A => {
                eax = self.m.r32(ebx.wrapping_add(0x130));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5090B9; continue; }
                pc = 0x509084;
                continue;
            }
            0x509084 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0xBB8);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = (self.m.r8(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                edx = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                let addo = 0x20;
                eax = eax.wrapping_add(0x20);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edx.wrapping_mul(4).wrapping_add(0x50001);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x5C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5090B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x5090B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508F90, 0x5090B9);
                pc = 0x5090B9;
                continue;
            }
            0x5090B9 => {
                fl_a = esi; fl_b = self.m.r32(esp.wrapping_add(0x4C));
                esi = esi.wrapping_sub(self.m.r32(esp.wrapping_add(0x4C)));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_a = edi; fl_b = ebp;
                edi = edi.wrapping_sub(ebp);
                edx = esp.wrapping_add(0x30);
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x34), (esi));
                eax = self.m.r32(ecx.wrapping_add(0x5C4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5090D7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5090D7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508F90, 0x5090D7);
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (2 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (2 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                ecx = esp.wrapping_add(0x38);
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5090F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x5090F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508F90, 0x5090F7);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7324));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x34);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x3DC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x50);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50912A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x50912A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508F90, 0x50912A);
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esp.wrapping_add(0x30), (edx));
                edx = esp.wrapping_add(0x30);
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x5C4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50914C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50914C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508F90, 0x50914C);
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x34));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x38));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x58));
                fl_c = ((eax as u64) >> (32 - 5)) as u32 & 1;
                eax = eax.wrapping_shl(5 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 5)) as u32 & 1;
                ecx = ecx.wrapping_shl(5 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = ebp; fl_b = ecx;
                ebp = ebp.wrapping_sub(ecx);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_mul(4).wrapping_add(0xD0000);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(eax.wrapping_add(0x524));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50918A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x50918A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x508F90, 0x50918A);
                pc = 0x50918A;
                continue;
            }
            0x50918A => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x38;
                esp = esp.wrapping_add(0x38);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5091a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5091a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5091A0, 0);
        let mut pc = 0x5091A0u32;
        loop {
            match pc {
            0x5091A0 => {
                fl_a = esp; fl_b = 0x20;
                esp = esp.wrapping_sub(0x20);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x28));
                fl_a = self.m.r32(ebx.wrapping_add(0x100)); fl_b = 0;
                eax = self.m.r32(ebx.wrapping_add(0x3C8));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                esi = ebx.wrapping_add(0x2E8);
                if fl_a == fl_b { pc = 0x5091CA; continue; }
                pc = 0x5091C4;
                continue;
            }
            0x5091C4 => {
                esi = ebx.wrapping_add(0x334);
                pc = 0x5091CA;
                continue;
            }
            0x5091CA => {
                ecx = self.m.r32(ebx.wrapping_add(0x84));
                eax = self.m.r32(ebx.wrapping_add(0x94));
                ebp = self.m.r32(ebx.wrapping_add(0x88));
                edx = self.m.r32(ebx.wrapping_add(0x90));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x12C));
                fl_a = ecx & ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                if (fl_a as i32) >= 0 { pc = 0x509215; continue; }
                pc = 0x5091FF;
                continue;
            }
            0x5091FF => {
                ecx = self.m.r32(eax.wrapping_add(0x3608));
                fl_a = ecx; fl_b = 0x100;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50921C; continue; }
                pc = 0x50920D;
                continue;
            }
            0x50920D => {
                ecx = self.m.r32(eax.wrapping_add(0x3604));
                pc = 0x50921C;
                continue;
            }
            0x509215 => {
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2600));
                pc = 0x50921C;
                continue;
            }
            0x50921C => {
                edi = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x50000);
                ecx = self.m.r32(eax.wrapping_add(0x45D8));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 3;
                ecx = ecx.wrapping_add(3);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(eax.wrapping_add(0x7640)); fl_b = ecx;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509255; continue; }
                pc = 0x50923C;
                continue;
            }
            0x50923C => {
                fl_a = self.m.r32(eax.wrapping_add(0x7648)); fl_b = 0;
                if fl_a == fl_b { pc = 0x509255; continue; }
                pc = 0x509245;
                continue;
            }
            0x509245 => {
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(edx.wrapping_add(0xDB08)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x509255; continue; }
                pc = 0x509251;
                continue;
            }
            0x509251 => {
                ecx = (ecx & !0xFF) | ((1) & 0xFF);
                pc = 0x509257;
                continue;
            }
            0x509255 => {
                ecx = (ecx & !0xFF) | ((0) & 0xFF);
                fl_a = 0; fl_b = 0;
                pc = 0x509257;
                continue;
            }
            0x509257 => {
                eax = self.m.r32(ebx.wrapping_add(0x37C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5093A3; continue; }
                pc = 0x509265;
                continue;
            }
            0x509265 => {
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x509275; continue; }
                pc = 0x509269;
                continue;
            }
            0x509269 => {
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x314));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5093A3; continue; }
                pc = 0x509275;
                continue;
            }
            0x509275 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5093A3; continue; }
                pc = 0x509282;
                continue;
            }
            0x509282 => {
                fl_a = (((ecx & 0xFF) & (ecx & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5092BA; continue; }
                pc = 0x509286;
                continue;
            }
            0x509286 => {
                { let v = 0x3E8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509291);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8786(&mut r) { self.gen_bt.push(0x509291); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x509291);
                ecx = eax;
                eax = 0x66666667;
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
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6643DC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1C98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5092B5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d125a(&mut r) { self.gen_bt.push(0x5092B5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x5092B5);
                let addo = 0x18;
                esp = esp.wrapping_add(0x18);
                fl_a = esp; fl_b = addo;
                pc = 0x5092DB;
                continue;
            }
            0x5092BA => {
                ecx = eax.wrapping_add(0x3E7);
                eax = 0x10624DD3;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                { let v = 0x8B1C98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5092DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x5092DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x5092DB);
                pc = 0x5092DB;
                continue;
            }
            0x5092DB => {
                fl_a = self.m.r32(ebx.wrapping_add(0x37C)); fl_b = 0xBB8;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509344; continue; }
                pc = 0x5092E7;
                continue;
            }
            0x5092E7 => {
                edi = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x77D4));
                eax = 0x51EB851F;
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
                fl_a = (((ecx & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50930E; continue; }
                pc = 0x509306;
                continue;
            }
            0x509306 => {
                eax = self.m.r32(edi.wrapping_add(0x732C));
                pc = 0x509314;
                continue;
            }
            0x50930E => {
                eax = self.m.r32(edi.wrapping_add(0x7324));
                pc = 0x509314;
                continue;
            }
            0x509314 => {
                edi = self.m.r32(edi.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(ebx.wrapping_add(0x3D8));
                ecx = esp.wrapping_add(0x3C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1C98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50933E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x50933E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x50933E);
                edi = self.m.r32(esp.wrapping_add(0x24));
                pc = 0x509377;
                continue;
            }
            0x509344 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x7324));
                eax = self.m.r32(eax.wrapping_add(0x7328));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x2C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x3C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebx.wrapping_add(0x3D8));
                { let v = 6; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x8B1C98; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509377);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb070(&mut r) { self.gen_bt.push(0x509377); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x509377);
                pc = 0x509377;
                continue;
            }
            0x509377 => {
                ecx = self.m.r32(esp.wrapping_add(0x28));
                edx = self.m.r32(esp.wrapping_add(0x34));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 0xFFEE0000;
                eax = eax.wrapping_add(0xFFEE0000);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ebp.wrapping_sub(0x120000);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5093A3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542200(&mut r) { self.gen_bt.push(0x5093A3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x5093A3);
                pc = 0x5093A3;
                continue;
            }
            0x5093A3 => {
                eax = self.m.r32(ebx.wrapping_add(0x330));
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5094A8; continue; }
                pc = 0x5093B2;
                continue;
            }
            0x5093B2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a == fl_b { pc = 0x509411; continue; }
                pc = 0x5093BB;
                continue;
            }
            0x5093BB => {
                ecx = self.m.r32(esi.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5093C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x5093C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x5093C3);
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                esi = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x5093D2; continue; }
                pc = 0x5093CC;
                continue;
            }
            0x5093CC => {
                esi = esi | 0x40000;
                fl_a = esi; fl_b = 0;
                pc = 0x5093D2;
                continue;
            }
            0x5093D2 => {
                ebx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ebx.wrapping_add(0x5CC));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x1C));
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
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(ebx.wrapping_add(0x524));
                let addo = 1;
                edi = edi.wrapping_add(1);
                fl_a = edi; fl_b = addo;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509407);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x509407); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x509407);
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
            0x509411 => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5094A8; continue; }
                pc = 0x50941A;
                continue;
            }
            0x50941A => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = 1;
                if fl_a != fl_b { pc = 0x509494; continue; }
                pc = 0x509423;
                continue;
            }
            0x509423 => {
                edi = self.m.r32(ebx.wrapping_add(0x398));
                esi = self.m.r32(ebx.wrapping_add(0x2C));
                self.m.w32(ebx.wrapping_add(0x3E8), (edi));
                ecx = self.m.r32(esi.wrapping_add(0x5CC));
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
                fl_a = (((eax & 0xFF) & 1) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x509454; continue; }
                pc = 0x50944C;
                continue;
            }
            0x50944C => {
                eax = self.m.r32(ebx.wrapping_add(0x36C));
                pc = 0x50945A;
                continue;
            }
            0x509454 => {
                eax = self.m.r32(ebx.wrapping_add(0x370));
                pc = 0x50945A;
                continue;
            }
            0x50945A => {
                ecx = ebp;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50946E; continue; }
                pc = 0x509467;
                continue;
            }
            0x509467 => {
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50946E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x50946E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x50946E);
                pc = 0x50946E;
                continue;
            }
            0x50946E => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                ecx = self.m.r32(esi.wrapping_add(0x524));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x2C));
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50948A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x50948A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x50948A);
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
            0x509494 => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5094A8; continue; }
                pc = 0x509499;
                continue;
            }
            0x509499 => {
                ecx = self.m.r32(ebx.wrapping_add(0x35C));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ecx;
                ebp = ebp.wrapping_add(ecx);
                fl_a = ebp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (ebp));
                pc = 0x5094A8;
                continue;
            }
            0x5094A8 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3A4)); fl_b = 0;
                ebp = self.m.r32(esi.wrapping_add(4));
                if fl_a == fl_b { pc = 0x5094BA; continue; }
                pc = 0x5094B4;
                continue;
            }
            0x5094B4 => {
                ebp = self.m.r32(ebx.wrapping_add(0x368));
                pc = 0x5094BA;
                continue;
            }
            0x5094BA => {
                eax = self.m.r32(esi.wrapping_add(8));
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x509598; continue; }
                pc = 0x5094C6;
                continue;
            }
            0x5094C6 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x50968C));
                continue;
            }
            0x5094CD => {
                eax = self.m.r32(ebx.wrapping_add(0x37C));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(ebx.wrapping_add(0x318)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5094D7)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = 0x10000;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x5094F3; continue; }
                pc = 0x5094E6;
                continue;
            }
            0x5094E6 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x3E8), (ecx));
                pc = 0x509598;
                continue;
            }
            0x5094F3 => {
                fl_a = ecx; fl_b = 0xFFFF;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509500; continue; }
                pc = 0x5094FB;
                continue;
            }
            0x5094FB => {
                ecx = 0xFFFF;
                pc = 0x509500;
                continue;
            }
            0x509500 => {
                self.m.w32(ebx.wrapping_add(0x3E8), (ecx));
                pc = 0x509598;
                continue;
            }
            0x50950B => {
                esi = self.m.r32(esp.wrapping_add(0x18));
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x509519; continue; }
                pc = 0x509513;
                continue;
            }
            0x509513 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = esi;
                if fl_a == fl_b { pc = 0x509598; continue; }
                pc = 0x509519;
                continue;
            }
            0x509519 => {
                edi = self.m.r32(esp.wrapping_add(0x14));
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509524);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x509524); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x509524);
                self.m.w32(ebx.wrapping_add(0x3E8), (eax));
                pc = 0x509598;
                continue;
            }
            0x50952C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                ecx = self.m.r32(ebx.wrapping_add(0x8C));
                self.m.w32(ebx.wrapping_add(0x3E8), (ecx));
                if fl_a == fl_b { pc = 0x509598; continue; }
                pc = 0x50953E;
                continue;
            }
            0x50953E => {
                fl_a = self.m.r32(ebx.wrapping_add(0x48)); fl_b = 0;
                if fl_a != fl_b { pc = 0x509598; continue; }
                pc = 0x509544;
                continue;
            }
            0x509544 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ebx.wrapping_add(0x98));
                { let p = (eax as i32 as i64) * (self.m.r32(edx.wrapping_add(0x8150)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x3E8), (eax));
                pc = 0x509598;
                continue;
            }
            0x509564 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 3;
                ecx = ecx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esp.wrapping_add(0x20), (ecx));
                self.m.w32(esp.wrapping_add(0x34), (eax));
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509596; continue; }
                pc = 0x50958D;
                continue;
            }
            0x50958D => {
                eax = 3;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                pc = 0x509596;
                continue;
            }
            0x509596 => {
                let addo = eax;
                ebp = ebp.wrapping_add(eax);
                fl_a = ebp; fl_b = addo;
                pc = 0x509598;
                continue;
            }
            0x509598 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x330)); fl_b = 4;
                edi = self.m.r32(ebx.wrapping_add(0x3E8));
                if fl_a != fl_b { pc = 0x509635; continue; }
                pc = 0x5095AB;
                continue;
            }
            0x5095AB => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3AC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5095FA; continue; }
                pc = 0x5095B4;
                continue;
            }
            0x5095B4 => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x5CC));
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 3;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x5095D1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx; fl_b = 0;
                edx = edx.wrapping_sub(0);
                if fl_a == fl_b { pc = 0x5095F2; continue; }
                pc = 0x5095D8;
                continue;
            }
            0x5095D8 => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x5095EA; continue; }
                pc = 0x5095DD;
                continue;
            }
            0x5095DD => {
                fl_a = edx; fl_b = 1;
                edx = edx.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x509600; continue; }
                pc = 0x5095E2;
                continue;
            }
            0x5095E2 => {
                ebp = self.m.r32(ebx.wrapping_add(0x34C));
                pc = 0x509600;
                continue;
            }
            0x5095EA => {
                ebp = self.m.r32(ebx.wrapping_add(0x348));
                pc = 0x509600;
                continue;
            }
            0x5095F2 => {
                ebp = self.m.r32(ebx.wrapping_add(0x344));
                pc = 0x509600;
                continue;
            }
            0x5095FA => {
                ebp = self.m.r32(ebx.wrapping_add(0x340));
                pc = 0x509600;
                continue;
            }
            0x509600 => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                edi = self.m.r32(esp.wrapping_add(0x14));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                esi = eax;
                esi = esi ^ edx;
                fl_a = esi; fl_b = 0;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                fl_a = esi; fl_b = edx;
                esi = esi.wrapping_sub(edx);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509616);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x509616); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x509616);
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                edi = eax;
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x3E8), (eax));
                if (fl_a as i32) >= 0 { pc = 0x509628; continue; }
                pc = 0x509624;
                continue;
            }
            0x509624 => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x509635;
                continue;
            }
            0x509628 => {
                fl_a = edi; fl_b = 0xFFFF;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509635; continue; }
                pc = 0x509630;
                continue;
            }
            0x509630 => {
                edi = 0xFFFF;
                pc = 0x509635;
                continue;
            }
            0x509635 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x509647; continue; }
                pc = 0x50963E;
                continue;
            }
            0x50963E => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x509652; continue; }
                pc = 0x509647;
                continue;
            }
            0x509647 => {
                ecx = ebp;
                edi = 0;
                fl_a = 0; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509650);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565d60(&mut r) { self.gen_bt.push(0x509650); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x509650);
                ebp = eax;
                pc = 0x509652;
                continue;
            }
            0x509652 => {
                fl_a = self.m.r32(esp.wrapping_add(0x20)); fl_b = 0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50965F; continue; }
                pc = 0x509659;
                continue;
            }
            0x509659 => {
                ebp = ebp | 0x40000;
                fl_a = ebp; fl_b = 0;
                pc = 0x50965F;
                continue;
            }
            0x50965F => {
                edx = self.m.r32(esp.wrapping_add(0x1C));
                eax = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x524));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 1;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x3C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509680);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_542060(&mut r) { self.gen_bt.push(0x509680); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5091A0, 0x509680);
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5096a0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5096a0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5096A0, 0);
        let mut pc = 0x5096A0u32;
        loop {
            match pc {
            0x5096A0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60A28B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5096C9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x5096C9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5096A0, 0x5096C9);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esi.wrapping_add(0x224));
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                if (fl_a as i32) >= 0 { pc = 0x50972A; continue; }
                pc = 0x5096DB;
                continue;
            }
            0x5096DB => {
                edi = self.m.r32(esi.wrapping_add(0x39C));
                ecx = self.m.r32(esi.wrapping_add(0x3A0));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ebx = eax;
                ebx = ebx ^ edx;
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509710; continue; }
                pc = 0x5096FB;
                continue;
            }
            0x5096FB => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                eax = eax & 0xB4;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                pc = 0x50972A;
                continue;
            }
            0x509710 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = edi & edi; fl_b = 0;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) >= 0) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0xFFFFFF4C;
                fl_a = ecx; fl_b = 0;
                let addo = 0x10E;
                ecx = ecx.wrapping_add(0x10E);
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                pc = 0x50972A;
                continue;
            }
            0x50972A => {
                fl_a = self.m.r32(esi.wrapping_add(0x44)); fl_b = 2;
                self.m.w8(esp.wrapping_add(0xF), ((fl_a == fl_b) as u32) as u8);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x218)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509A3C; continue; }
                pc = 0x509741;
                continue;
            }
            0x509741 => {
                ebp = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(ebp.wrapping_add(0x72A4));
                let addo = 7;
                eax = eax.wrapping_add(7);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x2BC;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x5099D6; continue; }
                pc = 0x509758;
                continue;
            }
            0x509758 => {
                ecx = self.m.r32(esi.wrapping_add(0x21C));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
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
                edx = self.m.r32(esi.wrapping_add(0x220));
                edx = edx.wrapping_mul(ecx);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edi = edx;
                fl_c = (edi >> (31 - 1)) & 1;
                edi = (edi >> (0x1F & 31));
                fl_a = edi; fl_b = 0;
                let addo = edx;
                edi = edi.wrapping_add(edx);
                fl_a = edi; fl_b = addo;
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x150), (ebx));
                edx = self.m.r32(ebp.wrapping_add(0x5CC));
                let addo = self.m.r32(ebp.wrapping_add(0x45EC));
                edx = edx.wrapping_add(self.m.r32(ebp.wrapping_add(0x45EC)));
                fl_a = edx; fl_b = addo;
                eax = edi;
                edx = edx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edx = edx.wrapping_add(0x3C6EF35F);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x45EC), (edx));
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                let addo = self.m.r32(edx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(edx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(edx.wrapping_add(0x45EC), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                eax = eax.wrapping_mul(self.m.r32(esi.wrapping_add(0x228)));
                edi = eax;
                eax = 0xB60B60B7;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                edi = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebp = edx;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                fl_c = (ebp >> (31 - 1)) & 1;
                ebp = (ebp >> (0x1F & 31));
                fl_a = ebp; fl_b = 0;
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                eax = 0xB60B60B7;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(esi.wrapping_add(0x288));
                let addo = edi;
                edx = edx.wrapping_add(edi);
                fl_a = edx; fl_b = addo;
                fl_c = (((edx as i32) >> (8 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (8 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edi = edx;
                fl_c = (edi >> (31 - 1)) & 1;
                edi = (edi >> (0x1F & 31));
                fl_a = edi; fl_b = 0;
                let addo = edx;
                ebp = ebp.wrapping_add(edx);
                fl_a = ebp; fl_b = addo;
                let addo = ebp;
                edi = edi.wrapping_add(ebp);
                fl_a = edi; fl_b = addo;
                fl_a = eax; fl_b = 3;
                if fl_a == fl_b { pc = 0x509919; continue; }
                pc = 0x50983D;
                continue;
            }
            0x50983D => {
                fl_a = eax; fl_b = 4;
                if fl_a == fl_b { pc = 0x509919; continue; }
                pc = 0x509846;
                continue;
            }
            0x509846 => {
                ebp = edi;
                fl_c = (((edi as i32) >> (6 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (6 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                edi = edi & 0x3FF;
                fl_a = edi; fl_b = 0;
                ebx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                ebp = ebp & 0x3F;
                fl_a = ebp; fl_b = 0;
                fl_c = ((ebp as u64) >> (32 - 10)) as u32 & 1;
                ebp = ebp.wrapping_shl(0xA & 31);
                fl_a = ebp; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = eax.wrapping_add(eax.wrapping_mul(2));
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                let addo = edx;
                edx = edx.wrapping_add(edx);
                fl_a = edx; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x140), (edx));
                ebx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = ebx;
                eax = eax.wrapping_sub(ebx);
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(0xFFFFFFE8);
                self.m.w32(esi.wrapping_add(0x144), (eax));
                ecx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x438));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = ecx.wrapping_add(eax.wrapping_mul(8));
                self.m.w32(esi.wrapping_add(0x138), (edx));
                ecx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ebx = self.m.r32(esp.wrapping_add(0x14));
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x43C));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                self.m.w32(esi.wrapping_add(0x13C), (ecx));
                pc = 0x50995B;
                continue;
            }
            0x509919 => {
                eax = self.m.r32(esi.wrapping_add(0x90));
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esi.wrapping_add(0x94));
                if fl_a != 0 { pc = 0x509935; continue; }
                pc = 0x509929;
                continue;
            }
            0x509929 => {
                fl_a = self.m.r32(esi.wrapping_add(0x3C8)); fl_b = eax;
                eax = (eax & !0xFF) | ((((fl_a as i32) >= (fl_b as i32)) as u32) & 0xFF);
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                pc = 0x509935;
                continue;
            }
            0x509935 => {
                edx = self.m.r32(esp.wrapping_add(0x438));
                self.m.w32(esi.wrapping_add(0x140), (eax));
                eax = self.m.r32(esp.wrapping_add(0x43C));
                self.m.w32(esi.wrapping_add(0x144), (ecx));
                self.m.w32(esi.wrapping_add(0x138), (edx));
                self.m.w32(esi.wrapping_add(0x13C), (eax));
                pc = 0x50995B;
                continue;
            }
            0x50995B => {
                { let v = 0x40C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509965);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x509965); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5096A0, 0x509965);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x3EC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509977);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x509977); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5096A0, 0x509977);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x430), (0));
                if fl_a == 0 { pc = 0x5099A9; continue; }
                pc = 0x50998D;
                continue;
            }
            0x50998D => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = esi.wrapping_add(0x130);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esi.wrapping_add(0x15C);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5099A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_507d10(&mut r) { self.gen_bt.push(0x5099A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5096A0, 0x5099A7);
                pc = 0x5099AB;
                continue;
            }
            0x5099A9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5099AB;
                continue;
            }
            0x5099AB => {
                fl_a = (((self.m.r8(esp.wrapping_add(0xF)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                self.m.w32(esp.wrapping_add(0x430), (0xFFFFFFFF));
                if fl_a == fl_b { pc = 0x5099C8; continue; }
                pc = 0x5099BD;
                continue;
            }
            0x5099BD => {
                edx = self.m.r32(eax);
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5099C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5099C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5096A0, 0x5099C8);
                pc = 0x5099C8;
                continue;
            }
            0x5099C8 => {
                fl_a = ebx; fl_b = self.m.r32(esi.wrapping_add(0x218));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x509741; continue; }
                pc = 0x5099D4;
                continue;
            }
            0x5099D4 => {
                pc = 0x509A3C;
                continue;
            }
            0x5099D6 => {
                eax = ebp;
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x3C;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509A3C; continue; }
                pc = 0x5099E4;
                continue;
            }
            0x5099E4 => {
                self.m.w32(eax.wrapping_add(0x4624), (6));
                eax = self.m.r32(0x7A0EE0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x509A0E; continue; }
                pc = 0x5099F7;
                continue;
            }
            0x5099F7 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x509A0E; continue; }
                pc = 0x509A03;
                continue;
            }
            0x509A03 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1C3C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1C3C)));
                fl_a = eax; fl_b = addo;
                pc = 0x509A33;
                continue;
            }
            0x509A0E => {
                eax = self.m.r32(0x7A0EDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x509A2E; continue; }
                pc = 0x509A17;
                continue;
            }
            0x509A17 => {
                ecx = self.m.r32(eax.wrapping_add(8));
                fl_a = self.m.r32(ecx.wrapping_add(0x1C3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x509A2E; continue; }
                pc = 0x509A23;
                continue;
            }
            0x509A23 => {
                eax = self.m.r32(eax.wrapping_add(4));
                let addo = self.m.r32(ecx.wrapping_add(0x1C3C));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x1C3C)));
                fl_a = eax; fl_b = addo;
                pc = 0x509A33;
                continue;
            }
            0x509A2E => {
                eax = self.m.r32(0x699344);
                pc = 0x509A33;
                continue;
            }
            0x509A33 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(0x7EF4), (eax));
                pc = 0x509A3C;
                continue;
            }
            0x509A3C => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x3D4)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x509AA3; continue; }
                pc = 0x509A45;
                continue;
            }
            0x509A45 => {
                eax = self.m.r32(esi.wrapping_add(0x130));
                fl_a = eax & eax; fl_b = 0;
                self.m.w8(esi.wrapping_add(0x3D4), (0) as u8);
                if fl_a == 0 { pc = 0x509AA3; continue; }
                pc = 0x509A56;
                continue;
            }
            0x509A56 => {
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x24));
                eax = self.m.r32(eax.wrapping_add(0x50));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x509AA3; continue; }
                pc = 0x509A64;
                continue;
            }
            0x509A64 => {
                ecx = 0x14;
                pc = 0x509A70;
                continue;
            }
            0x509A70 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x509A7B; continue; }
                pc = 0x509A75;
                continue;
            }
            0x509A75 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x509A83; continue; }
                pc = 0x509A7B;
                continue;
            }
            0x509A7B => {
                eax = self.m.r32(eax);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x509A70; continue; }
                pc = 0x509A81;
                continue;
            }
            0x509A81 => {
                pc = 0x509AA3;
                continue;
            }
            0x509A83 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x509AA3; continue; }
                pc = 0x509A8A;
                continue;
            }
            0x509A8A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x1C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x86; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509AA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x509AA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5096A0, 0x509AA3);
                pc = 0x509AA3;
                continue;
            }
            0x509AA3 => {
                ecx = self.m.r32(esp.wrapping_add(0x428));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x428;
                esp = esp.wrapping_add(0x428);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x509ac0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_509ac0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x509AC0, 0);
        let mut pc = 0x509AC0u32;
        loop {
            match pc {
            0x509AC0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                fl_a = self.m.r32(edi.wrapping_add(0x2EC)); fl_b = 0x4A;
                if fl_a != fl_b { pc = 0x509AE8; continue; }
                pc = 0x509AD8;
                continue;
            }
            0x509AD8 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x40; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509AE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x509AE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509AC0, 0x509AE8);
                pc = 0x509AE8;
                continue;
            }
            0x509AE8 => {
                eax = self.m.r32(edi.wrapping_add(0x2E4));
                esi = self.m.r32(edi.wrapping_add(0x2E0));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509AFB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547cb0(&mut r) { self.gen_bt.push(0x509AFB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509AC0, 0x509AFB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x509B3D; continue; }
                pc = 0x509AFF;
                continue;
            }
            0x509AFF => {
                ecx = self.m.r32(edi.wrapping_add(0x130));
                edx = self.m.r32(edi.wrapping_add(0x2DC));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(edi.wrapping_add(0x2D8));
                ecx = ecx.wrapping_mul(self.m.r32(edi.wrapping_add(0x2E0)));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = self.m.r32(ebp.wrapping_add(8));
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
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = ebx;
                ecx = ecx.wrapping_add(ebx);
                fl_a = ecx; fl_b = addo;
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509B3D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_548080(&mut r) { self.gen_bt.push(0x509B3D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509AC0, 0x509B3D);
                pc = 0x509B3D;
                continue;
            }
            0x509B3D => {
                eax = self.m.r32(edi.wrapping_add(0x210));
                fl_a = eax; fl_b = 3;
                if fl_a > fl_b { pc = 0x509B79; continue; }
                pc = 0x509B48;
                continue;
            }
            0x509B48 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x509B84));
                continue;
            }
            0x509B4F => {
                fl_a = self.m.r32(edi.wrapping_add(0x150)); fl_b = 0;
                if fl_a != fl_b { pc = 0x509B79; continue; }
                pc = 0x509B58;
                continue;
            }
            0x509B58 => {
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509B64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5096a0(&mut r) { self.gen_bt.push(0x509B64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509AC0, 0x509B64);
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
            0x509B6D => {
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509B79);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_509d70(&mut r) { self.gen_bt.push(0x509B79); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509AC0, 0x509B79);
                pc = 0x509B79;
                continue;
            }
            0x509B79 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x509ba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_509ba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x509BA0, 0);
        let mut pc = 0x509BA0u32;
        loop {
            match pc {
            0x509BA0 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60AC78; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x44;
                esp = esp.wrapping_sub(0x44);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x17);
                self.m.w32(esp.wrapping_add(0x10), (0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509BD3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x509BD3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509BA0, 0x509BD3);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(edi.wrapping_add(0x130));
                self.m.w32(esp.wrapping_add(0x20), (ebx));
                self.m.w32(esp.wrapping_add(0x24), (0x40000));
                self.m.w32(esp.wrapping_add(0x28), (ebx));
                self.m.w32(esp.wrapping_add(0x2C), (8));
                self.m.w32(esp.wrapping_add(0x30), (1));
                self.m.w32(esp.wrapping_add(0x34), (0x1388));
                self.m.w32(esp.wrapping_add(0x38), (0x64));
                self.m.w32(esp.wrapping_add(0x3C), (ebx));
                self.m.w32(esp.wrapping_add(0x40), (ebx));
                self.m.w32(esp.wrapping_add(0x44), (eax));
                pc = 0x509C1B;
                continue;
            }
            0x509C1B => {
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 1;
                { let v = (self.m.r32(esp.wrapping_add(0xC)).wrapping_sub(1)); self.m.w32(esp.wrapping_add(0xC), v); }
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x5CC));
                let addo = self.m.r32(edx.wrapping_add(0x45EC));
                ecx = ecx.wrapping_add(self.m.r32(edx.wrapping_add(0x45EC)));
                fl_a = ecx; fl_b = addo;
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(edx.wrapping_add(0x45EC), (ecx));
                edx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(edx.wrapping_add(0x24));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x188;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x509D01; continue; }
                pc = 0x509C92;
                continue;
            }
            0x509C92 => {
                esi = self.m.r32(ebp.wrapping_add(8));
                fl_a = esi; fl_b = ebx;
                edx = eax.wrapping_add(esi.wrapping_mul(1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509CB0; continue; }
                pc = 0x509C9C;
                continue;
            }
            0x509C9C => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509CAE; continue; }
                pc = 0x509CA0;
                continue;
            }
            0x509CA0 => {
                fl_a = edx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509CAE; continue; }
                pc = 0x509CA4;
                continue;
            }
            0x509CA4 => {
                self.m.w32(esp.wrapping_add(0x18), (0x80000000));
                pc = 0x509CC6;
                continue;
            }
            0x509CAE => {
                fl_a = esi; fl_b = ebx;
                pc = 0x509CB0;
                continue;
            }
            0x509CB0 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509CC2; continue; }
                pc = 0x509CB2;
                continue;
            }
            0x509CB2 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509CC2; continue; }
                pc = 0x509CB6;
                continue;
            }
            0x509CB6 => {
                fl_a = edx; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x18), (0x7FFFFFFF));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x509CC6; continue; }
                pc = 0x509CC2;
                continue;
            }
            0x509CC2 => {
                self.m.w32(esp.wrapping_add(0x18), (edx));
                pc = 0x509CC6;
                continue;
            }
            0x509CC6 => {
                edx = self.m.r32(ebp.wrapping_add(0xC));
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = edx; fl_b = ebx;
                eax = ecx.wrapping_add(edx.wrapping_mul(1));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509CE7; continue; }
                pc = 0x509CD3;
                continue;
            }
            0x509CD3 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509CE5; continue; }
                pc = 0x509CD7;
                continue;
            }
            0x509CD7 => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509CE5; continue; }
                pc = 0x509CDB;
                continue;
            }
            0x509CDB => {
                self.m.w32(esp.wrapping_add(0x1C), (0x80000000));
                pc = 0x509D12;
                continue;
            }
            0x509CE5 => {
                fl_a = edx; fl_b = ebx;
                pc = 0x509CE7;
                continue;
            }
            0x509CE7 => {
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509CFB; continue; }
                pc = 0x509CE9;
                continue;
            }
            0x509CE9 => {
                fl_a = ecx; fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x509CFB; continue; }
                pc = 0x509CED;
                continue;
            }
            0x509CED => {
                fl_a = eax; fl_b = ebx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509CFB; continue; }
                pc = 0x509CF1;
                continue;
            }
            0x509CF1 => {
                self.m.w32(esp.wrapping_add(0x1C), (0x7FFFFFFF));
                pc = 0x509D12;
                continue;
            }
            0x509CFB => {
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                pc = 0x509D12;
                continue;
            }
            0x509D01 => {
                let addo = self.m.r32(ebp.wrapping_add(8));
                eax = eax.wrapping_add(self.m.r32(ebp.wrapping_add(8)));
                fl_a = eax; fl_b = addo;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(ebp.wrapping_add(0xC));
                ecx = ecx.wrapping_add(self.m.r32(ebp.wrapping_add(0xC)));
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                pc = 0x509D12;
                continue;
            }
            0x509D12 => {
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509D1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x509D1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509BA0, 0x509D1C);
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509D2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x509D2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509BA0, 0x509D2A);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x14), (esi));
                fl_a = esi; fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x54), (ebx));
                if fl_a == fl_b { pc = 0x509D4A; continue; }
                pc = 0x509D39;
                continue;
            }
            0x509D39 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509D4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x509D4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509BA0, 0x509D4A);
                pc = 0x509D4A;
                continue;
            }
            0x509D4A => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = ebx;
                self.m.w32(esp.wrapping_add(0x54), (0xFFFFFFFF));
                if fl_a != fl_b { pc = 0x509C1B; continue; }
                pc = 0x509D5C;
                continue;
            }
            0x509D5C => {
                ecx = self.m.r32(esp.wrapping_add(0x4C));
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x509d70 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_509d70(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x509D70, 0);
        let mut pc = 0x509D70u32;
        loop {
            match pc {
            0x509D70 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B748; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x34;
                esp = esp.wrapping_sub(0x34);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x48));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x50));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x17);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509D9E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x509D9E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509D70, 0x509D9E);
                ecx = self.m.r32(esi.wrapping_add(0x21C));
                self.m.w32(esp.wrapping_add(0x54), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(esi.wrapping_add(0x220));
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x218));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = self.m.r32(esi.wrapping_add(0x224));
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x34), (eax));
                eax = self.m.r32(esi.wrapping_add(0x130));
                { let v = 0xD8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (ebx));
                self.m.w32(esp.wrapping_add(0x18), (ebp));
                self.m.w32(esp.wrapping_add(0x20), (0x40000));
                self.m.w32(esp.wrapping_add(0x28), (8));
                self.m.w32(esp.wrapping_add(0x2C), (1));
                self.m.w32(esp.wrapping_add(0x34), (ecx));
                self.m.w32(esp.wrapping_add(0x3C), (edx));
                self.m.w32(esp.wrapping_add(0x40), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509E0D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x509E0D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509D70, 0x509E0D);
                { let v = 0xB8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509E1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x509E1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509D70, 0x509E1C);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x50), (edi));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x48), (0));
                if fl_a == 0 { pc = 0x509E41; continue; }
                pc = 0x509E2F;
                continue;
            }
            0x509E2F => {
                edx = self.m.r32(esp.wrapping_add(0x54));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esp.wrapping_add(0x14);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509E41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_54f4c0(&mut r) { self.gen_bt.push(0x509E41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509D70, 0x509E41);
                pc = 0x509E41;
                continue;
            }
            0x509E41 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x3B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509E56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546e20(&mut r) { self.gen_bt.push(0x509E56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509D70, 0x509E56);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x509E9A; continue; }
                pc = 0x509E5A;
                continue;
            }
            0x509E5A => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x8140));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                ecx = eax.wrapping_add(eax.wrapping_mul(8));
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                ecx = ecx.wrapping_add(ecx);
                fl_a = ecx; fl_b = addo;
                self.m.w8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x7F14), (1) as u8);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = eax.wrapping_add(eax.wrapping_mul(8)).wrapping_add(0x1FC8);
                self.m.w32(edx.wrapping_add(eax.wrapping_mul(4)), (0));
                eax = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7F18), (ebx));
                edx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x7F1C), (ebp));
                pc = 0x509E9A;
                continue;
            }
            0x509E9A => {
                ecx = self.m.r32(esp.wrapping_add(0x40));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x40;
                esp = esp.wrapping_add(0x40);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x509eb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_509eb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x509EB0, 0);
        let mut pc = 0x509EB0u32;
        loop {
            match pc {
            0x509EB0 => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x88));
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                fl_a = self.m.r32(esi.wrapping_add(0x100)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a != fl_b { pc = 0x509EED; continue; }
                pc = 0x509ECB;
                continue;
            }
            0x509ECB => {
                edx = self.m.r32(esi.wrapping_add(0x90));
                self.m.w32(esi.wrapping_add(0x104), (edx));
                edx = self.m.r32(esi.wrapping_add(0x94));
                self.m.w32(esi.wrapping_add(0x108), (edx));
                self.m.w32(esi.wrapping_add(0x100), (1));
                pc = 0x509EED;
                continue;
            }
            0x509EED => {
                edx = self.m.r32(esi.wrapping_add(0x148));
                fl_a = edx; fl_b = eax;
                edx = edx.wrapping_sub(eax);
                eax = self.m.r32(esi.wrapping_add(0x14C));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (edx));
                edx = esp.wrapping_add(0x10);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = self.m.r32(ecx.wrapping_add(0x5C4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509F15);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x509F15); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509EB0, 0x509F15);
                ebx = eax;
                fl_a = ebx; fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50A00F; continue; }
                pc = 0x509F23;
                continue;
            }
            0x509F23 => {
                edi = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edi.wrapping_add(0x77C0));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = ecx;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 3;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                edx = ecx;
                fl_c = (((eax as i32) >> (2 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (2 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = edx; fl_b = ebx;
                edx = edx.wrapping_sub(ebx);
                fl_a = edx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x509F4A; continue; }
                pc = 0x509F42;
                continue;
            }
            0x509F42 => {
                fl_a = edx; fl_b = ecx;
                eax = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x509F4A; continue; }
                pc = 0x509F48;
                continue;
            }
            0x509F48 => {
                eax = edx;
                pc = 0x509F4A;
                continue;
            }
            0x509F4A => {
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(edi.wrapping_add(0x77C0)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x509F4B)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x104)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x104), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x104)); fl_b = addo;
                eax = self.m.r32(esp.wrapping_add(0x14));
                ebx = self.m.r32(esi.wrapping_add(0x104));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x108)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x108), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x108)); fl_b = addo;
                ecx = self.m.r32(esi.wrapping_add(0x108));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = ebx; fl_b = 0xFFF00000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509F98; continue; }
                pc = 0x509F91;
                continue;
            }
            0x509F91 => {
                ebp = 0xFFF00000;
                pc = 0x509FA7;
                continue;
            }
            0x509F98 => {
                fl_a = ebx; fl_b = 0x100000;
                ebp = 0x100000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x509FA7; continue; }
                pc = 0x509FA5;
                continue;
            }
            0x509FA5 => {
                ebp = ebx;
                pc = 0x509FA7;
                continue;
            }
            0x509FA7 => {
                fl_a = ebp; fl_b = ebx;
                if fl_a != fl_b { pc = 0x509FE3; continue; }
                pc = 0x509FAB;
                continue;
            }
            0x509FAB => {
                fl_a = ecx; fl_b = 0xFFF00000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x509FBA; continue; }
                pc = 0x509FB3;
                continue;
            }
            0x509FB3 => {
                edi = 0xFFF00000;
                pc = 0x509FC9;
                continue;
            }
            0x509FBA => {
                fl_a = ecx; fl_b = 0x100000;
                edi = 0x100000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x509FC9; continue; }
                pc = 0x509FC7;
                continue;
            }
            0x509FC7 => {
                edi = ecx;
                pc = 0x509FC9;
                continue;
            }
            0x509FC9 => {
                fl_a = edi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x509FF7; continue; }
                pc = 0x509FCD;
                continue;
            }
            0x509FCD => {
                eax = edi;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509FDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x509FDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509EB0, 0x509FDF);
                ebp = eax;
                pc = 0x509FF7;
                continue;
            }
            0x509FE3 => {
                eax = ebp;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x509FF5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x509FF5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x509EB0, 0x509FF5);
                edi = eax;
                pc = 0x509FF7;
                continue;
            }
            0x509FF7 => {
                self.m.w32(esi.wrapping_add(0x104), (ebp));
                self.m.w32(esi.wrapping_add(0x108), (edi));
                self.m.w32(esi.wrapping_add(0x90), (ebp));
                self.m.w32(esi.wrapping_add(0x94), (edi));
                pc = 0x50A00F;
                continue;
            }
            0x50A00F => {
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

    /// WA 0x50a020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50a020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50A020, 0);
        let mut pc = 0x50A020u32;
        loop {
            match pc {
            0x50A020 => {
                fl_a = esp; fl_b = 0x30;
                esp = esp.wrapping_sub(0x30);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x38));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                edx = self.m.r32(ebx.wrapping_add(0x88));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(ebx.wrapping_add(0x84));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x148));
                fl_a = ecx; fl_b = ebp;
                ecx = ecx.wrapping_sub(ebp);
                self.m.w32(esp.wrapping_add(0x30), (ecx));
                self.m.w32(esp.wrapping_add(0x2C), (ecx));
                ecx = self.m.r32(ebx.wrapping_add(0x14C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebx.wrapping_add(0x108));
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebx.wrapping_add(0x104));
                self.m.w32(esp.wrapping_add(0x24), (edx));
                edx = esp.wrapping_add(0x38);
                self.m.w32(esp.wrapping_add(0x3C), (ecx));
                eax = self.m.r32(eax.wrapping_add(0x5C4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x2C), (edi));
                self.m.w32(esp.wrapping_add(0x34), (ebp));
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A082);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A082); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A020, 0x50A082);
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = esp.wrapping_add(0x38);
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                self.m.w32(esp.wrapping_add(0x38), (edi));
                self.m.w32(esp.wrapping_add(0x3C), (esi));
                eax = self.m.r32(ecx.wrapping_add(0x5C4));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A09E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A09E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A020, 0x50A09E);
                edi = self.m.r32(esp.wrapping_add(0x3C));
                esi = self.m.r32(esp.wrapping_add(0x38));
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A0B1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x50A0B1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A020, 0x50A0B1);
                esi = self.m.r32(esp.wrapping_add(0x24));
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_c = (((esi as i32) >> (16 - 1)) as u32) & 1;
                esi = (((esi as i32) >> (0x10 & 31)) as u32);
                fl_a = esi; fl_b = 0;
                ecx = esi.wrapping_sub(5);
                edi = eax;
                self.m.w32(esp.wrapping_add(0x44), (5));
                self.m.w32(esp.wrapping_add(0x1C), (0));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                pc = 0x50A0D4;
                continue;
            }
            0x50A0D4 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x28));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A0E5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A0E5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A020, 0x50A0E5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50A117; continue; }
                pc = 0x50A0E9;
                continue;
            }
            0x50A0E9 => {
                edx = self.m.r32(esp.wrapping_add(0x44));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x28));
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A0FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A0FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A020, 0x50A0FC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50A121; continue; }
                pc = 0x50A100;
                continue;
            }
            0x50A100 => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 5;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_sub(5)); self.m.w32(esp.wrapping_add(0x14), v); }
                let addo = 5;
                eax = eax.wrapping_add(5);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 0x19;
                self.m.w32(esp.wrapping_add(0x44), (eax));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50A0D4; continue; }
                pc = 0x50A115;
                continue;
            }
            0x50A115 => {
                pc = 0x50A129;
                continue;
            }
            0x50A117 => {
                self.m.w32(esp.wrapping_add(0x1C), (0xFFFFFFFF));
                pc = 0x50A129;
                continue;
            }
            0x50A121 => {
                self.m.w32(esp.wrapping_add(0x1C), (1));
                pc = 0x50A129;
                continue;
            }
            0x50A129 => {
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                fl_c = (((ebp as i32) >> (16 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (0x10 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                fl_a = ebp; fl_b = 0x12C;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50A13D; continue; }
                pc = 0x50A138;
                continue;
            }
            0x50A138 => {
                ebp = 0x12C;
                pc = 0x50A13D;
                continue;
            }
            0x50A13D => {
                ecx = self.m.r32(esp.wrapping_add(0x30));
                edx = self.m.r32(esp.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x44), (ecx));
                self.m.w32(esp.wrapping_add(0x14), (edx));
                ecx = edi;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x30), (edx));
                esi = edi;
                esi = esi & 0x3F;
                fl_a = esi; fl_b = 0;
                fl_c = ((esi as u64) >> (32 - 10)) as u32 & 1;
                esi = esi.wrapping_shl(0xA & 31);
                fl_a = esi; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C60));
                eax = eax.wrapping_add(eax.wrapping_mul(4));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x2C), (eax));
                eax = self.m.r32(ecx.wrapping_mul(4).wrapping_add(0x6A1C64));
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                self.m.w32(esp.wrapping_add(0x30), (edx));
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = self.m.r32(esp.wrapping_add(0x30));
                eax = eax.wrapping_add(self.m.r32(esp.wrapping_add(0x30)));
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = eax;
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = eax;
                esi = esi.wrapping_sub(eax);
                let addo = esi;
                esi = esi.wrapping_add(esi);
                fl_a = esi; fl_b = addo;
                pc = 0x50A1C0;
                continue;
            }
            0x50A1C0 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                eax = self.m.r32(ecx);
                eax = self.m.r32(eax.wrapping_add(0x28));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(esp.wrapping_add(0x48));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A1DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A1DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A020, 0x50A1DB);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50A1F4; continue; }
                pc = 0x50A1DF;
                continue;
            }
            0x50A1DF => {
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                let addo = ecx;
                { let v = (self.m.r32(esp.wrapping_add(0x44)).wrapping_add(ecx)); self.m.w32(esp.wrapping_add(0x44), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x44)); fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(esi)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                fl_a = ebp; fl_b = 0x14;
                ebp = ebp.wrapping_sub(0x14);
                fl_a = ebp & ebp; fl_b = 0;
                if (fl_a as i32) > 0 { pc = 0x50A1C0; continue; }
                pc = 0x50A1F2;
                continue;
            }
            0x50A1F2 => {
                pc = 0x50A22E;
                continue;
            }
            0x50A1F4 => {
                ecx = self.m.r32(esp.wrapping_add(0x1C));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a != 0 { pc = 0x50A2A6; continue; }
                pc = 0x50A200;
                continue;
            }
            0x50A200 => {
                fl_a = self.m.r32(esp.wrapping_add(0x34)); fl_b = ecx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50A210; continue; }
                pc = 0x50A206;
                continue;
            }
            0x50A206 => {
                fl_a = self.m.r32(esp.wrapping_add(0x28)); fl_b = ecx;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50A2C4; continue; }
                pc = 0x50A210;
                continue;
            }
            0x50A210 => {
                fl_c = ((ebp as u64) >> (32 - 16)) as u32 & 1;
                ebp = ebp.wrapping_shl(0x10 & 31);
                fl_a = ebp; fl_b = 0;
                eax = 0x5D9F7391;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                pc = 0x50A226;
                continue;
            }
            0x50A226 => {
                self.m.w32(esp.wrapping_add(0x20), (0xC0000));
                pc = 0x50A22E;
                continue;
            }
            0x50A22E => {
                ecx = edi;
                fl_c = (((edi as i32) >> (6 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (6 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                edi = edi & 0x3FF;
                fl_a = edi; fl_b = 0;
                esi = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = esi;
                eax = eax.wrapping_sub(esi);
                ecx = ecx & 0x3F;
                fl_a = ecx; fl_b = 0;
                fl_c = ((ecx as u64) >> (32 - 10)) as u32 & 1;
                ecx = ecx.wrapping_shl(0xA & 31);
                fl_a = ecx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = esi;
                ebp = ebp.wrapping_add(esi);
                fl_a = ebp; fl_b = addo;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebp = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C60));
                esi = eax;
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1C64));
                esi = (esi >> 16) | (edx.wrapping_shl(16));
                fl_a = esi; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                let addo = ebp;
                ecx = ecx.wrapping_add(ebp);
                fl_a = ecx; fl_b = addo;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_a = esi; fl_b = 0xFFF00000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50A2E2; continue; }
                pc = 0x50A29F;
                continue;
            }
            0x50A29F => {
                esi = 0xFFF00000;
                pc = 0x50A2EF;
                continue;
            }
            0x50A2A6 => {
                eax = self.m.r32(esp.wrapping_add(0x28));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x50A2B5; continue; }
                pc = 0x50A2AE;
                continue;
            }
            0x50A2AE => {
                fl_a = ecx; fl_b = 1;
                if fl_a == fl_b { pc = 0x50A2C4; continue; }
                pc = 0x50A2B3;
                continue;
            }
            0x50A2B3 => {
                fl_a = eax & eax; fl_b = 0;
                pc = 0x50A2B5;
                continue;
            }
            0x50A2B5 => {
                if (fl_a as i32) >= 0 { pc = 0x50A210; continue; }
                pc = 0x50A2BB;
                continue;
            }
            0x50A2BB => {
                fl_a = ecx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x50A210; continue; }
                pc = 0x50A2C4;
                continue;
            }
            0x50A2C4 => {
                ebp = ebp.wrapping_mul(0xFFFF0000);
                eax = 0x5D9F7391;
                { let p = (eax as i32 as i64) * (ebp as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                edi = edi.wrapping_add(eax);
                fl_a = edi; fl_b = addo;
                pc = 0x50A226;
                continue;
            }
            0x50A2E2 => {
                fl_a = esi; fl_b = 0x100000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50A2EF; continue; }
                pc = 0x50A2EA;
                continue;
            }
            0x50A2EA => {
                esi = 0x100000;
                pc = 0x50A2EF;
                continue;
            }
            0x50A2EF => {
                fl_a = eax; fl_b = 0xFFF00000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50A2FD; continue; }
                pc = 0x50A2F6;
                continue;
            }
            0x50A2F6 => {
                eax = 0xFFF00000;
                pc = 0x50A309;
                continue;
            }
            0x50A2FD => {
                fl_a = eax; fl_b = 0x100000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50A309; continue; }
                pc = 0x50A304;
                continue;
            }
            0x50A304 => {
                eax = 0x100000;
                pc = 0x50A309;
                continue;
            }
            0x50A309 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x104), (esi));
                self.m.w32(ebx.wrapping_add(0x90), (esi));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(ebx.wrapping_add(0x108), (eax));
                self.m.w32(ebx.wrapping_add(0x94), (eax));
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

    /// WA 0x50a330 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50a330(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50A330, 0);
        let mut pc = 0x50A330u32;
        loop {
            match pc {
            0x50A330 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = self.m.r32(eax.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x5CC));
                let addo = self.m.r32(ecx.wrapping_add(0x45EC));
                eax = eax.wrapping_add(self.m.r32(ecx.wrapping_add(0x45EC)));
                fl_a = eax; fl_b = addo;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45EC), (eax));
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                let addo = 0x28000;
                eax = eax.wrapping_add(0x28000);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0x1C)));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = edx;
                fl_c = (esi >> (31 - 1)) & 1;
                esi = (esi >> (0x1F & 31));
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                eax = 0xB60B60B7;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                let addo = edi;
                edx = edx.wrapping_add(edi);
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
                ebx = eax;
                edi = eax;
                edx = eax;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                ecx = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1C60));
                let addo = 0x100;
                eax = eax.wrapping_add(0x100);
                fl_a = eax; fl_b = addo;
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
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_c = (((edi as i32) >> (6 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (6 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = edi & 0x3FF;
                fl_a = edi; fl_b = 0;
                ecx = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(edi.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ebx = ebx & 0x3F;
                fl_a = ebx; fl_b = 0;
                fl_c = ((ebx as u64) >> (32 - 10)) as u32 & 1;
                ebx = ebx.wrapping_shl(0xA & 31);
                fl_a = ebx; fl_b = 0;
                { let p = (eax as i32 as i64) * (ebx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                ebp = self.m.r32(esp.wrapping_add(0x20));
                ebp = self.m.r32(ebp);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                ecx = self.m.r32(esp.wrapping_add(0x20));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                eax = eax.wrapping_mul(self.m.r32(ecx.wrapping_add(0x3C8)));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebp.wrapping_add(0x44));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A422);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A422); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A330, 0x50A422);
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

    /// WA 0x50a430 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50a430(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50A430, 0);
        let mut pc = 0x50A430u32;
        loop {
            match pc {
            0x50A430 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = self.m.r32(ebx.wrapping_add(0x3AC)); fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == fl_b { pc = 0x50A708; continue; }
                pc = 0x50A448;
                continue;
            }
            0x50A448 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x528));
                edi = self.m.r32(ecx.wrapping_add(0x22C));
                let addo = 0x1999;
                { let v = (self.m.r32(ebx.wrapping_add(0x3B4)).wrapping_add(0x1999)); self.m.w32(ebx.wrapping_add(0x3B4), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x3B4)); fl_b = addo;
                esi = self.m.r32(ebx.wrapping_add(0x3B4));
                edx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x5F;
                ecx = esi.wrapping_add(0x1999);
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50A499; continue; }
                pc = 0x50A481;
                continue;
            }
            0x50A481 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A489);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3516(&mut r) { self.gen_bt.push(0x50A489); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A489);
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A497);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3516(&mut r) { self.gen_bt.push(0x50A497); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A497);
                pc = 0x50A4C3;
                continue;
            }
            0x50A499 => {
                eax = esi;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ebp = eax;
                ebp = (ebp >> 16) | (edx.wrapping_shl(16));
                fl_a = ebp; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ecx;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x50A4C3;
                continue;
            }
            0x50A4C3 => {
                edx = self.m.r32(ebx.wrapping_add(0x3C0));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = esi;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = self.m.r32(ebx.wrapping_add(0x3C4));
                eax = esi;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                esi = eax;
                let addo = self.m.r32(ebx.wrapping_add(0x3BC));
                esi = esi.wrapping_add(self.m.r32(ebx.wrapping_add(0x3BC)));
                fl_a = esi; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = ebp;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                ebp = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let p = (eax as i32 as i64) * (self.m.r32(ebx.wrapping_add(0x3C0)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ebx.wrapping_add(0x3B8));
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((ebp as i32) >> (1 - 1)) as u32) & 1;
                ebp = (((ebp as i32) >> (1 & 31)) as u32);
                fl_a = ebp; fl_b = 0;
                let addo = esi;
                ebp = ebp.wrapping_add(esi);
                fl_a = ebp; fl_b = addo;
                esi = eax;
                eax = self.m.r32(esp.wrapping_add(0x14));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(ebx.wrapping_add(0x3C4)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                fl_a = ecx; fl_b = edi;
                ecx = ecx.wrapping_sub(edi);
                let addo = ecx;
                esi = esi.wrapping_add(ecx);
                fl_a = esi; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x18));
                let addo = self.m.r32(ebx.wrapping_add(0x3BC));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x3BC)));
                fl_a = ecx; fl_b = addo;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x24), (edi));
                edi = eax;
                fl_a = 0; fl_b = edi;
                edi = 0u32.wrapping_sub(edi);
                self.m.w32(esp.wrapping_add(0x18), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A554);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_575730(&mut r) { self.gen_bt.push(0x50A554); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A554);
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = eax;
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edi = 3;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = edi as i32 as i64; if d == 0 { return Err(Gap::Insn(0x50A565)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                fl_a = edx & edx; fl_b = 0;
                if fl_a != 0 { pc = 0x50A57F; continue; }
                pc = 0x50A56B;
                continue;
            }
            0x50A56B => {
                eax = self.m.r32(esp.wrapping_add(0x24));
                { let v = 0x14; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x2666; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A57F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546f70(&mut r) { self.gen_bt.push(0x50A57F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A57F);
                pc = 0x50A57F;
                continue;
            }
            0x50A57F => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edi = self.m.r32(esp.wrapping_add(0x24));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                eax = ebp;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (((edi as i32) >> (16 - 1)) as u32) & 1;
                edi = (((edi as i32) >> (0x10 & 31)) as u32);
                fl_a = edi; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                eax = self.m.r32(edx.wrapping_add(0x10));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A5A0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A5A0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A5A0);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50A5C9; continue; }
                pc = 0x50A5A4;
                continue;
            }
            0x50A5A4 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(ecx.wrapping_add(0x20));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0x10));
                let addo = 6;
                eax = eax.wrapping_add(6);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A5BC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A5BC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A5BC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50A5C9; continue; }
                pc = 0x50A5C0;
                continue;
            }
            0x50A5C0 => {
                let addo = 0xFFFFFFFF;
                { let v = (self.m.r32(ebx.wrapping_add(0x3AC)).wrapping_add(0xFFFFFFFF)); self.m.w32(ebx.wrapping_add(0x3AC), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x3AC)); fl_b = addo;
                pc = 0x50A5D3;
                continue;
            }
            0x50A5C9 => {
                self.m.w32(ebx.wrapping_add(0x3AC), (0xA));
                pc = 0x50A5D3;
                continue;
            }
            0x50A5D3 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x20));
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A5E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A5E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A5E8);
                ecx = self.m.r32(esp.wrapping_add(0x24));
                eax = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(ebx.wrapping_add(0x90), (esi));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esi = ebx;
                self.m.w32(ebx.wrapping_add(0x94), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A606);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50A606); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A606);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50A615; continue; }
                pc = 0x50A60A;
                continue;
            }
            0x50A60A => {
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A615);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50A615); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A615);
                pc = 0x50A615;
                continue;
            }
            0x50A615 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50A631; continue; }
                pc = 0x50A624;
                continue;
            }
            0x50A624 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3AC)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50A708; continue; }
                pc = 0x50A631;
                continue;
            }
            0x50A631 => {
                esi = self.m.r32(ebx.wrapping_add(0x3B4));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x48), (ecx));
                self.m.w32(ebx.wrapping_add(0x3AC), (ecx));
                self.m.w32(ebx.wrapping_add(0x3B0), (1));
                edx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0x10000;
                esi = esi.wrapping_add(0x10000);
                fl_a = esi; fl_b = addo;
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x18F;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50A66F; continue; }
                pc = 0x50A661;
                continue;
            }
            0x50A661 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A66D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3516(&mut r) { self.gen_bt.push(0x50A66D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A66D);
                pc = 0x50A685;
                continue;
            }
            0x50A66F => {
                eax = esi;
                { let p = (eax as i32 as i64) * (esi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (self.m.r32(esp.wrapping_add(0x1C)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x50A685;
                continue;
            }
            0x50A685 => {
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                ecx = self.m.r32(ebx.wrapping_add(0x3B8));
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x24));
                ecx = ecx.wrapping_sub(self.m.r32(esp.wrapping_add(0x24)));
                eax = esi;
                { let p = (eax as i32 as i64) * (self.m.r32(ebx.wrapping_add(0x3C0)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                edi = eax;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = esi;
                { let p = (eax as i32 as i64) * (self.m.r32(ebx.wrapping_add(0x3C4)) as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                edi = edi.wrapping_add(ecx);
                fl_a = edi; fl_b = addo;
                ecx = eax;
                eax = self.m.r32(esp.wrapping_add(0x1C));
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = ebp;
                eax = eax.wrapping_sub(ebp);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                let addo = self.m.r32(ebx.wrapping_add(0x3BC));
                ecx = ecx.wrapping_add(self.m.r32(ebx.wrapping_add(0x3BC)));
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = 0xFF9C0000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50A6D9; continue; }
                pc = 0x50A6D2;
                continue;
            }
            0x50A6D2 => {
                esi = 0xFF9C0000;
                pc = 0x50A6E8;
                continue;
            }
            0x50A6D9 => {
                fl_a = ecx; fl_b = 0x20000;
                esi = 0x20000;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50A6E8; continue; }
                pc = 0x50A6E6;
                continue;
            }
            0x50A6E6 => {
                esi = ecx;
                pc = 0x50A6E8;
                continue;
            }
            0x50A6E8 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A6EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5b3501(&mut r) { self.gen_bt.push(0x50A6EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A430, 0x50A6EF);
                edx = eax;
                eax = edi;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x90), (eax));
                self.m.w32(ebx.wrapping_add(0x94), (esi));
                pc = 0x50A708;
                continue;
            }
            0x50A708 => {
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
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50a720 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50a720(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50A720, 0);
        let mut pc = 0x50A720u32;
        loop {
            match pc {
            0x50A720 => {
                fl_a = esp; fl_b = 0x10;
                esp = esp.wrapping_sub(0x10);
                eax = self.m.r32(esi.wrapping_add(0x134));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(0x130));
                fl_a = edi & edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x18), (edi));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                if fl_a == 0 { pc = 0x50A7CB; continue; }
                pc = 0x50A742;
                continue;
            }
            0x50A742 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                ecx = esp.wrapping_add(0x13);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(esp.wrapping_add(0x23), (0) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A758);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_501340(&mut r) { self.gen_bt.push(0x50A758); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A720, 0x50A758);
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ebx = eax;
                eax = self.m.r32(ecx.wrapping_add(0x24));
                edx = self.m.r32(eax.wrapping_add(0xD778));
                fl_a = edx; fl_b = 0xD2;
                edx = edx.wrapping_sub(0xD2);
                fl_a = edx; fl_b = 0x112;
                if fl_a >= fl_b { pc = 0x50A7B4; continue; }
                pc = 0x50A774;
                continue;
            }
            0x50A774 => {
                fl_a = (((self.m.r8(esp.wrapping_add(0x13)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x50A7B4; continue; }
                pc = 0x50A77B;
                continue;
            }
            0x50A77B => {
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0xD9AF)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF) & (eax & 0xFF)) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50A790; continue; }
                pc = 0x50A785;
                continue;
            }
            0x50A785 => {
                eax = (eax & 0xFF);
                fl_a = self.m.r32(esi.wrapping_add(0x118)); fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50A7B4; continue; }
                pc = 0x50A790;
                continue;
            }
            0x50A790 => {
                edi = self.m.r32(esi.wrapping_add(0x37C));
                let addo = 1;
                { let v = (self.m.r32(esi.wrapping_add(0x118)).wrapping_add(1)); self.m.w32(esi.wrapping_add(0x118), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x118)); fl_b = addo;
                ebp = self.m.r32(esi.wrapping_add(0x118));
                eax = edi;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ebp as i32 as i64; if d == 0 { return Err(Gap::Insn(0x50A7A6)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = edi;
                eax = eax.wrapping_add(edi);
                fl_a = eax; fl_b = addo;
                edi = self.m.r32(esp.wrapping_add(0x18));
                self.m.w32(esi.wrapping_add(0x37C), (eax));
                pc = 0x50A7B4;
                continue;
            }
            0x50A7B4 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x50A7CB; continue; }
                pc = 0x50A7B8;
                continue;
            }
            0x50A7B8 => {
                ecx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1B2;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50A742; continue; }
                pc = 0x50A7CB;
                continue;
            }
            0x50A7CB => {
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

    /// WA 0x50a7e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50a7e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50A7E0, 0);
        let mut pc = 0x50A7E0u32;
        loop {
            match pc {
            0x50A7E0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A7EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a720(&mut r) { self.gen_bt.push(0x50A7EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A7E0, 0x50A7EA);
                fl_a = self.m.r32(esi.wrapping_add(0x394)); fl_b = 1;
                eax = esi;
                if fl_a != fl_b { pc = 0x50A805; continue; }
                pc = 0x50A7F5;
                continue;
            }
            0x50A7F5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A7FA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50ac60(&mut r) { self.gen_bt.push(0x50A7FA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A7E0, 0x50A7FA);
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A801);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a820(&mut r) { self.gen_bt.push(0x50A801); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A7E0, 0x50A801);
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
            0x50A805 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A80A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a900(&mut r) { self.gen_bt.push(0x50A80A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A7E0, 0x50A80A);
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A811);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a820(&mut r) { self.gen_bt.push(0x50A811); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A7E0, 0x50A811);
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

    /// WA 0x50a820 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50a820(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50A820, 0);
        let mut pc = 0x50A820u32;
        loop {
            match pc {
            0x50A820 => {
                eax = 0;
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B6A8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 8;
                esp = esp.wrapping_sub(8);
                fl_a = self.m.r32(edi.wrapping_add(0x3A4)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50A8BE; continue; }
                pc = 0x50A841;
                continue;
            }
            0x50A841 => {
                fl_a = self.m.r32(edi.wrapping_add(0x110)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50A8BE; continue; }
                pc = 0x50A84A;
                continue;
            }
            0x50A84A => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(edi.wrapping_add(0x84));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(edi.wrapping_add(0x88));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x19);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A864);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50A864); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A820, 0x50A864);
                { let v = 0x88; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A872);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50A872); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A820, 0x50A872);
                { let v = 0x68; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A87E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50A87E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A820, 0x50A87E);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x10), (esi));
                fl_a = esi & esi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (0));
                if fl_a == 0 { pc = 0x50A8BB; continue; }
                pc = 0x50A891;
                continue;
            }
            0x50A891 => {
                eax = self.m.r32(edi.wrapping_add(0x130));
                ecx = self.m.r32(edi.wrapping_add(0x364));
                edx = self.m.r32(edi.wrapping_add(0x3C8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x10));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x40000;
                ebp = ebp.wrapping_add(0x40000);
                fl_a = ebp; fl_b = addo;
                fl_c = ((edx as u64) >> (32 - 18)) as u32 & 1;
                edx = edx.wrapping_shl(0x12 & 31);
                fl_a = edx; fl_b = 0;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ebx; fl_b = edx;
                ebx = ebx.wrapping_sub(edx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A8BB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_554750(&mut r) { self.gen_bt.push(0x50A8BB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A820, 0x50A8BB);
                pc = 0x50A8BB;
                continue;
            }
            0x50A8BB => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x50A8BE;
                continue;
            }
            0x50A8BE => {
                eax = self.m.r32(edi.wrapping_add(0x360));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50A8E9; continue; }
                pc = 0x50A8C8;
                continue;
            }
            0x50A8C8 => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x360), (eax));
                if (fl_a as i32) > 0 { pc = 0x50A8E9; continue; }
                pc = 0x50A8D5;
                continue;
            }
            0x50A8D5 => {
                self.m.w32(edi.wrapping_add(0x360), (0));
                self.m.w32(edi.wrapping_add(0x3A4), (1));
                pc = 0x50A8E9;
                continue;
            }
            0x50A8E9 => {
                ecx = self.m.r32(esp.wrapping_add(8));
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

    /// WA 0x50a900 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50a900(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50A900, 0);
        let mut pc = 0x50A900u32;
        loop {
            match pc {
            0x50A900 => {
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x388)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x14), (0));
                if fl_a == fl_b { pc = 0x50A95A; continue; }
                pc = 0x50A91A;
                continue;
            }
            0x50A91A => {
                eax = self.m.r32(esi.wrapping_add(0x130));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50A95A; continue; }
                pc = 0x50A924;
                continue;
            }
            0x50A924 => {
                ecx = self.m.r32(esi.wrapping_add(0x134));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = self.m.r32(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4090)); fl_b = 0x79;
                if fl_a != fl_b { pc = 0x50A95A; continue; }
                pc = 0x50A945;
                continue;
            }
            0x50A945 => {
                { let v = 0x19; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x28;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A952);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a330(&mut r) { self.gen_bt.push(0x50A952); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50A952);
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
            0x50A95A => {
                fl_a = self.m.r32(esi.wrapping_add(0xA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50AB92; continue; }
                pc = 0x50A967;
                continue;
            }
            0x50A967 => {
                fl_a = self.m.r32(esi.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50AB92; continue; }
                pc = 0x50A974;
                continue;
            }
            0x50A974 => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A97B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x50A97B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50A97B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50AB92; continue; }
                pc = 0x50A983;
                continue;
            }
            0x50A983 => {
                eax = self.m.r32(esi.wrapping_add(0x84));
                ecx = self.m.r32(esi.wrapping_add(0x33C));
                self.m.w32(esp.wrapping_add(0x18), (eax));
                eax = self.m.r32(esi.wrapping_add(0x88));
                fl_c = ((ecx as u64) >> (32 - 17)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x11 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = 0x51EB851F;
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
                ecx = ecx.wrapping_mul(self.m.r32(esi.wrapping_add(0x3C8)));
                edx = self.m.r32(esi.wrapping_add(0x340));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A9D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500100(&mut r) { self.gen_bt.push(0x50A9D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50A9D2);
                ebp = self.m.r32(esp.wrapping_add(0x1C));
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x50A9E8; continue; }
                pc = 0x50A9DC;
                continue;
            }
            0x50A9DC => {
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50A9E8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50A9E8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50A9E8);
                pc = 0x50A9E8;
                continue;
            }
            0x50A9E8 => {
                fl_a = ebx; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x50AA38; continue; }
                pc = 0x50A9ED;
                continue;
            }
            0x50A9ED => {
                eax = self.m.r32(esi.wrapping_add(0x344));
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50AA0A; continue; }
                pc = 0x50A9F7;
                continue;
            }
            0x50A9F7 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AA02);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50AA02); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AA02);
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
            0x50AA0A => {
                if (fl_a as i32) <= 0 { pc = 0x50AA2D; continue; }
                pc = 0x50AA0C;
                continue;
            }
            0x50AA0C => {
                fl_a = self.m.r32(esi.wrapping_add(0x350)); fl_b = 1;
                if fl_a == fl_b { pc = 0x50AA2D; continue; }
                pc = 0x50AA15;
                continue;
            }
            0x50AA15 => {
                ecx = self.m.r32(esi.wrapping_add(0x348));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AA22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a330(&mut r) { self.gen_bt.push(0x50AA22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AA22);
                eax = self.m.r32(esi.wrapping_add(0x34C));
                pc = 0x50AB5E;
                continue;
            }
            0x50AA2D => {
                fl_a = self.m.r32(esi.wrapping_add(0x350)); fl_b = 0;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50AA5A; continue; }
                pc = 0x50AA36;
                continue;
            }
            0x50AA36 => {
                pc = 0x50AA52;
                continue;
            }
            0x50AA38 => {
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x50AA5A; continue; }
                pc = 0x50AA3C;
                continue;
            }
            0x50AA3C => {
                fl_a = self.m.r32(esi.wrapping_add(0x350)); fl_b = ebx;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50AA52; continue; }
                pc = 0x50AA44;
                continue;
            }
            0x50AA44 => {
                ecx = self.m.r32(esi.wrapping_add(0x3C8));
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                self.m.w32(esi.wrapping_add(0x3C8), (ecx));
                pc = 0x50AA52;
                continue;
            }
            0x50AA52 => {
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x50AA5A;
                continue;
            }
            0x50AA5A => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x5E0));
                ecx = ebp;
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50AA7E; continue; }
                pc = 0x50AA6C;
                continue;
            }
            0x50AA6C => {
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x10000;
                eax = eax.wrapping_sub(0x10000);
                ebp = eax;
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x50AA7E;
                continue;
            }
            0x50AA7E => {
                fl_a = self.m.r32(esi.wrapping_add(0x350)); fl_b = 0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50AB04; continue; }
                pc = 0x50AA87;
                continue;
            }
            0x50AA87 => {
                eax = ebp;
                fl_a = eax; fl_b = self.m.r32(esp.wrapping_add(0x20));
                eax = eax.wrapping_sub(self.m.r32(esp.wrapping_add(0x20)));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x40000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50AAA1; continue; }
                pc = 0x50AA99;
                continue;
            }
            0x50AA99 => {
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x50AAA1;
                continue;
            }
            0x50AAA1 => {
                edx = self.m.r32(esi.wrapping_add(0x3C8));
                ebx = self.m.r32(esp.wrapping_add(0x18));
                edx = edx.wrapping_mul(0x3C0000);
                let addo = ebx;
                edx = edx.wrapping_add(ebx);
                fl_a = edx; fl_b = addo;
                edi = ebp.wrapping_sub(0x80000);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AABF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50AABF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AABF);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50AADD; continue; }
                pc = 0x50AAC3;
                continue;
            }
            0x50AAC3 => {
                eax = self.m.r32(esi.wrapping_add(0x3C8));
                eax = eax.wrapping_mul(0x1E0000);
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AAD9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50AAD9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AAD9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50AAE7; continue; }
                pc = 0x50AADD;
                continue;
            }
            0x50AADD => {
                self.m.w32(esp.wrapping_add(0x14), (1));
                pc = 0x50AAEE;
                continue;
            }
            0x50AAE7 => {
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50AB08; continue; }
                pc = 0x50AAEE;
                continue;
            }
            0x50AAEE => {
                edi = ebp.wrapping_sub(0x300000);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AAFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50AAFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AAFA);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50AB08; continue; }
                pc = 0x50AAFE;
                continue;
            }
            0x50AAFE => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x50AB08;
                continue;
            }
            0x50AB04 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x50AB08;
                continue;
            }
            0x50AB08 => {
                ecx = self.m.r32(esi.wrapping_add(0x34));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                self.m.w32(esp.wrapping_add(0x24), (ecx));
                self.m.w32(esi.wrapping_add(0x34), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AB1E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50AB1E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AB1E);
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = 0;
                edx = self.m.r32(esp.wrapping_add(0x20));
                self.m.w32(esi.wrapping_add(0x34), (edx));
                if fl_a == fl_b { pc = 0x50AB92; continue; }
                pc = 0x50AB2C;
                continue;
            }
            0x50AB2C => {
                eax = self.m.r32(esi.wrapping_add(0x350));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50AB92; continue; }
                pc = 0x50AB36;
                continue;
            }
            0x50AB36 => {
                if (fl_a as i32) >= 0 { pc = 0x50AB4B; continue; }
                pc = 0x50AB38;
                continue;
            }
            0x50AB38 => {
                eax = self.m.r32(esi);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AB43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50AB43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AB43);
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
            0x50AB4B => {
                ecx = self.m.r32(esi.wrapping_add(0x354));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AB58);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a330(&mut r) { self.gen_bt.push(0x50AB58); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AB58);
                eax = self.m.r32(esi.wrapping_add(0x358));
                pc = 0x50AB5E;
                continue;
            }
            0x50AB5E => {
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50AB92; continue; }
                pc = 0x50AB62;
                continue;
            }
            0x50AB62 => {
                edx = self.m.r32(esi.wrapping_add(0x2C));
                ecx = self.m.r32(edx.wrapping_add(0x5CC));
                fl_a = ecx; fl_b = self.m.r32(esi.wrapping_add(0x390));
                ecx = ecx.wrapping_sub(self.m.r32(esi.wrapping_add(0x390)));
                fl_a = ecx; fl_b = 0x19;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50AB92; continue; }
                pc = 0x50AB76;
                continue;
            }
            0x50AB76 => {
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AB83);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff020(&mut r) { self.gen_bt.push(0x50AB83); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50A900, 0x50AB83);
                edx = self.m.r32(esi.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x5CC));
                self.m.w32(esi.wrapping_add(0x390), (eax));
                pc = 0x50AB92;
                continue;
            }
            0x50AB92 => {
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

    /// WA 0x50aba0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50aba0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50ABA0, 0);
        let mut pc = 0x50ABA0u32;
        loop {
            match pc {
            0x50ABA0 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x354));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50AC09; continue; }
                pc = 0x50ABB3;
                continue;
            }
            0x50ABB3 => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                fl_a = eax & eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x354), (eax));
                if (fl_a as i32) > 0 { pc = 0x50AC58; continue; }
                pc = 0x50ABC4;
                continue;
            }
            0x50ABC4 => {
                eax = self.m.r32(esi.wrapping_add(0x130));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50ABF7; continue; }
                pc = 0x50ABCE;
                continue;
            }
            0x50ABCE => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50ABDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50ABDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50ABA0, 0x50ABDD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50ABF7; continue; }
                pc = 0x50ABE1;
                continue;
            }
            0x50ABE1 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4D; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50ABF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50ABF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50ABA0, 0x50ABF7);
                pc = 0x50ABF7;
                continue;
            }
            0x50ABF7 => {
                self.m.w32(esi.wrapping_add(0x354), (0));
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x410;
                esp = esp.wrapping_add(0x410);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x50AC09 => {
                fl_a = self.m.r32(esi.wrapping_add(0x358)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50AC58; continue; }
                pc = 0x50AC12;
                continue;
            }
            0x50AC12 => {
                eax = self.m.r32(esi.wrapping_add(0x350));
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x50AC2F; continue; }
                pc = 0x50AC1D;
                continue;
            }
            0x50AC1D => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x50AC34; continue; }
                pc = 0x50AC22;
                continue;
            }
            0x50AC22 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AC27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_509eb0(&mut r) { self.gen_bt.push(0x50AC27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50ABA0, 0x50AC27);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AC2D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a020(&mut r) { self.gen_bt.push(0x50AC2D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50ABA0, 0x50AC2D);
                pc = 0x50AC34;
                continue;
            }
            0x50AC2F => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AC34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_509eb0(&mut r) { self.gen_bt.push(0x50AC34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50ABA0, 0x50AC34);
                pc = 0x50AC34;
                continue;
            }
            0x50AC34 => {
                let addo = 0xFFFFFFEC;
                { let v = (self.m.r32(esi.wrapping_add(0x358)).wrapping_add(0xFFFFFFEC)); self.m.w32(esi.wrapping_add(0x358), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x358)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x358)); fl_b = 0;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50AC58; continue; }
                pc = 0x50AC44;
                continue;
            }
            0x50AC44 => {
                self.m.w32(esi.wrapping_add(0x358), (0));
                self.m.w32(esi.wrapping_add(0x100), (0));
                pc = 0x50AC58;
                continue;
            }
            0x50AC58 => {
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

    /// WA 0x50ac60 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50ac60(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50AC60, 0);
        let mut pc = 0x50AC60u32;
        loop {
            match pc {
            0x50AC60 => {
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                eax = self.m.r32(esi.wrapping_add(0x84));
                ebx = self.m.r32(esi.wrapping_add(0x2C));
                self.m.w32(esp.wrapping_add(0x10), (eax));
                eax = self.m.r32(esi.wrapping_add(0x88));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x5E0));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                ecx = ecx.wrapping_mul(4).wrapping_add(4);
                ebp = ecx;
                ecx = self.m.r32(esi.wrapping_add(0x398));
                eax = ecx;
                fl_c = (((eax as i32) >> (6 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (6 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                eax = eax & 0x3FF;
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = edi;
                eax = eax.wrapping_sub(edi);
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
                edx = ecx;
                fl_c = (((ecx as i32) >> (6 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (6 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0x3FF;
                fl_a = ecx; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (edi));
                edi = eax;
                let addo = self.m.r32(esp.wrapping_add(0x1C));
                edi = edi.wrapping_add(self.m.r32(esp.wrapping_add(0x1C)));
                fl_a = edi; fl_b = addo;
                let addo = 0x100;
                ecx = ecx.wrapping_add(0x100);
                fl_a = ecx; fl_b = addo;
                edx = edx & 0x3F;
                fl_a = edx; fl_b = 0;
                edi = edi.wrapping_mul(ebp);
                eax = ecx;
                ecx = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1860));
                eax = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x6A1864));
                fl_a = eax; fl_b = ecx;
                eax = eax.wrapping_sub(ecx);
                fl_c = ((edx as u64) >> (32 - 10)) as u32 & 1;
                edx = edx.wrapping_shl(0xA & 31);
                fl_a = edx; fl_b = 0;
                { let p = (eax as i32 as i64) * (edx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                eax = (eax >> 16) | (edx.wrapping_shl(16));
                fl_a = eax; fl_b = 0;
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(ebp);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                fl_c = (((edx as i32) >> (16 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (0x10 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x90), (edi));
                self.m.w32(esi.wrapping_add(0x94), (eax));
                edx = self.m.r32(ebx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x3C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50AD8B; continue; }
                pc = 0x50AD29;
                continue;
            }
            0x50AD29 => {
                ecx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = ecx & ecx; fl_b = 0;
                edx = edi.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x50AD45; continue; }
                pc = 0x50AD34;
                continue;
            }
            0x50AD34 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50AD43; continue; }
                pc = 0x50AD38;
                continue;
            }
            0x50AD38 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x50AD43; continue; }
                pc = 0x50AD3C;
                continue;
            }
            0x50AD3C => {
                ecx = 0x80000000;
                pc = 0x50AD56;
                continue;
            }
            0x50AD43 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x50AD45;
                continue;
            }
            0x50AD45 => {
                if (fl_a as i32) <= 0 { pc = 0x50AD54; continue; }
                pc = 0x50AD47;
                continue;
            }
            0x50AD47 => {
                fl_a = edi & edi; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x50AD54; continue; }
                pc = 0x50AD4B;
                continue;
            }
            0x50AD4B => {
                fl_a = edx & edx; fl_b = 0;
                ecx = 0x7FFFFFFF;
                if (fl_a as i32) < 0 { pc = 0x50AD56; continue; }
                pc = 0x50AD54;
                continue;
            }
            0x50AD54 => {
                ecx = edx;
                pc = 0x50AD56;
                continue;
            }
            0x50AD56 => {
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx & ecx; fl_b = 0;
                edx = eax.wrapping_add(ecx.wrapping_mul(1));
                if (fl_a as i32) >= 0 { pc = 0x50AD78; continue; }
                pc = 0x50AD65;
                continue;
            }
            0x50AD65 => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50AD76; continue; }
                pc = 0x50AD69;
                continue;
            }
            0x50AD69 => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x50AD76; continue; }
                pc = 0x50AD6D;
                continue;
            }
            0x50AD6D => {
                edx = 0x80000000;
                ebp = edx;
                pc = 0x50AD97;
                continue;
            }
            0x50AD76 => {
                fl_a = ecx & ecx; fl_b = 0;
                pc = 0x50AD78;
                continue;
            }
            0x50AD78 => {
                if (fl_a as i32) <= 0 { pc = 0x50AD87; continue; }
                pc = 0x50AD7A;
                continue;
            }
            0x50AD7A => {
                fl_a = eax & eax; fl_b = 0;
                if (fl_a as i32) <= 0 { pc = 0x50AD87; continue; }
                pc = 0x50AD7E;
                continue;
            }
            0x50AD7E => {
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50AD87; continue; }
                pc = 0x50AD82;
                continue;
            }
            0x50AD82 => {
                edx = 0x7FFFFFFF;
                pc = 0x50AD87;
                continue;
            }
            0x50AD87 => {
                ebp = edx;
                pc = 0x50AD97;
                continue;
            }
            0x50AD8B => {
                let addo = edi;
                { let v = (self.m.r32(esp.wrapping_add(0x14)).wrapping_add(edi)); self.m.w32(esp.wrapping_add(0x14), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x14)); fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(esp.wrapping_add(0x18)).wrapping_add(eax)); self.m.w32(esp.wrapping_add(0x18), v); }
                fl_a = self.m.r32(esp.wrapping_add(0x18)); fl_b = addo;
                ebp = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x50AD97;
                continue;
            }
            0x50AD97 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50ADA3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50ADA3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50ADA3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50ADB2; continue; }
                pc = 0x50ADA7;
                continue;
            }
            0x50ADA7 => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50ADB2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50ADB2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50ADB2);
                pc = 0x50ADB2;
                continue;
            }
            0x50ADB2 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                ebx = ebp;
                fl_c = (((ebx as i32) >> (16 - 1)) as u32) & 1;
                ebx = (((ebx as i32) >> (0x10 & 31)) as u32);
                fl_a = ebx; fl_b = 0;
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50AE07; continue; }
                pc = 0x50ADC2;
                continue;
            }
            0x50ADC2 => {
                fl_a = self.m.r32(esi.wrapping_add(0x34)) & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x50ADD4; continue; }
                pc = 0x50ADCB;
                continue;
            }
            0x50ADCB => {
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50ADD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50b020(&mut r) { self.gen_bt.push(0x50ADD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50ADD2);
                pc = 0x50AE2C;
                continue;
            }
            0x50ADD4 => {
                fl_a = self.m.r32(esi.wrapping_add(0x38C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50AE2C; continue; }
                pc = 0x50ADDD;
                continue;
            }
            0x50ADDD => {
                edx = self.m.r32(esi);
                eax = self.m.r32(edx.wrapping_add(0x30));
                ecx = esi;
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50ADE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50ADE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50ADE6);
                fl_a = self.m.r32(esi.wrapping_add(0x378)); fl_b = 0;
                self.m.w32(esi.wrapping_add(0x38C), (1));
                if fl_a == fl_b { pc = 0x50AE2C; continue; }
                pc = 0x50ADF9;
                continue;
            }
            0x50ADF9 => {
                { let v = 0x10020; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AE05);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508b50(&mut r) { self.gen_bt.push(0x50AE05); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50AE05);
                pc = 0x50AE2C;
                continue;
            }
            0x50AE07 => {
                fl_a = self.m.r32(esi.wrapping_add(0x38C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50AE22; continue; }
                pc = 0x50AE10;
                continue;
            }
            0x50AE10 => {
                eax = self.m.r32(esi.wrapping_add(0x378));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50AE22; continue; }
                pc = 0x50AE1A;
                continue;
            }
            0x50AE1A => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AE22);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508b50(&mut r) { self.gen_bt.push(0x50AE22); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50AE22);
                pc = 0x50AE22;
                continue;
            }
            0x50AE22 => {
                self.m.w32(esi.wrapping_add(0x38C), (0));
                pc = 0x50AE2C;
                continue;
            }
            0x50AE2C => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x24), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AE3F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50AE3F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50AE3F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50AE59; continue; }
                pc = 0x50AE43;
                continue;
            }
            0x50AE43 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AE59);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50AE59); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50AE59);
                pc = 0x50AE59;
                continue;
            }
            0x50AE59 => {
                ecx = self.m.r32(esi.wrapping_add(0x2C));
                fl_a = ebx; fl_b = self.m.r32(ecx.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50AE79; continue; }
                pc = 0x50AE64;
                continue;
            }
            0x50AE64 => {
                self.m.w32(ecx.wrapping_add(0x7790), (0x32));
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
            0x50AE79 => {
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
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                let addo = 0x3C6EF35F;
                edi = edi.wrapping_add(0x3C6EF35F);
                fl_a = edi; fl_b = addo;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x2C));
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                eax = ebp.wrapping_add(edx.wrapping_mul(4));
                self.m.w32(ebx.wrapping_add(0x45F0), (edi));
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx.wrapping_add(edi.wrapping_mul(4));
                eax = 0x80000;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AF29);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x50AF29); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AC60, 0x50AF29);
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

    /// WA 0x50af40 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50af40(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50AF40, 0);
        let mut pc = 0x50AF40u32;
        loop {
            match pc {
            0x50AF40 => {
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = 1;
                esi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x394), (eax));
                self.m.w32(edi.wrapping_add(0x48), (eax));
                eax = self.m.r32(edi.wrapping_add(0x130));
                fl_a = eax; fl_b = esi;
                self.m.w32(edi.wrapping_add(0x90), (esi));
                self.m.w32(edi.wrapping_add(0x94), (esi));
                self.m.w32(edi.wrapping_add(0x398), (esi));
                self.m.w32(edi.wrapping_add(0x3E8), (esi));
                if fl_a == fl_b { pc = 0x50AFA6; continue; }
                pc = 0x50AF7D;
                continue;
            }
            0x50AF7D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0;
                fl_a = 0; fl_b = 0;
                edx = esi.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AF8C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50AF8C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AF40, 0x50AF8C);
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x50AFA6; continue; }
                pc = 0x50AF90;
                continue;
            }
            0x50AF90 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x4F; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AFA6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50AFA6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AF40, 0x50AFA6);
                pc = 0x50AFA6;
                continue;
            }
            0x50AFA6 => {
                eax = self.m.r32(edi.wrapping_add(0x374));
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x50AFBF; continue; }
                pc = 0x50AFB0;
                continue;
            }
            0x50AFB0 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AFBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x50AFBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AF40, 0x50AFBF);
                pc = 0x50AFBF;
                continue;
            }
            0x50AFBF => {
                ebx = self.m.r32(edi.wrapping_add(0x378));
                fl_a = ebx; fl_b = esi;
                if fl_a == fl_b { pc = 0x50AFF8; continue; }
                pc = 0x50AFC9;
                continue;
            }
            0x50AFC9 => {
                esi = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AFD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508c10(&mut r) { self.gen_bt.push(0x50AFD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AF40, 0x50AFD0);
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0xE8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50AFE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_546c20(&mut r) { self.gen_bt.push(0x50AFE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50AF40, 0x50AFE5);
                fl_a = eax; fl_b = 0xFFFFFFFF;
                self.m.w32(edi.wrapping_add(0x3E4), (eax));
                if fl_a != fl_b { pc = 0x50AFF8; continue; }
                pc = 0x50AFF0;
                continue;
            }
            0x50AFF0 => {
                fl_a = 0; fl_b = ebx;
                ebx = 0u32.wrapping_sub(ebx);
                self.m.w32(edi.wrapping_add(0x3E4), (ebx));
                pc = 0x50AFF8;
                continue;
            }
            0x50AFF8 => {
                eax = self.m.r32(edi.wrapping_add(0x338));
                eax = eax | self.m.r32(edi.wrapping_add(0x2D4));
                fl_a = eax; fl_b = 0;
                self.m.w32(edi.wrapping_add(0x34), (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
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

    /// WA 0x50b020 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50b020(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50B020, 0);
        let mut pc = 0x50B020u32;
        loop {
            match pc {
            0x50B020 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x40C;
                esp = esp.wrapping_sub(0x40C);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                ecx = self.m.r32(esi.wrapping_add(0x90));
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(esi.wrapping_add(0x94));
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi.wrapping_add(0x90), (eax));
                eax = 0x55555556;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                edx = self.m.r32(esi.wrapping_add(0x398));
                eax = 0;
                fl_a = 0; fl_b = 0;
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                fl_a = edx; fl_b = 0x8000;
                eax = (eax & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                self.m.w32(esi.wrapping_add(0x94), (ecx));
                self.m.w32(esi.wrapping_add(0x394), (2));
                self.m.w32(esi.wrapping_add(0x48), (0));
                eax = eax.wrapping_add(eax.wrapping_mul(1)).wrapping_sub(1);
                self.m.w32(esi.wrapping_add(0x3C8), (eax));
                eax = self.m.r32(esi.wrapping_add(0x130));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50B0ED; continue; }
                pc = 0x50B09F;
                continue;
            }
            0x50B09F => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                self.m.w32(esp.wrapping_add(0xC), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B0AE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50B0AE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B020, 0x50B0AE);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50B0C8; continue; }
                pc = 0x50B0B2;
                continue;
            }
            0x50B0B2 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x50; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B0C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B0C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B020, 0x50B0C8);
                pc = 0x50B0C8;
                continue;
            }
            0x50B0C8 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = ecx.wrapping_add(0x14);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B0D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdf90(&mut r) { self.gen_bt.push(0x50B0D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B020, 0x50B0D3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50B0ED; continue; }
                pc = 0x50B0D7;
                continue;
            }
            0x50B0D7 => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B0ED);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B0ED); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B020, 0x50B0ED);
                pc = 0x50B0ED;
                continue;
            }
            0x50B0ED => {
                fl_a = self.m.r32(esi.wrapping_add(0x378)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50B0FB; continue; }
                pc = 0x50B0F6;
                continue;
            }
            0x50B0F6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B0FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508c10(&mut r) { self.gen_bt.push(0x50B0FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B020, 0x50B0FB);
                pc = 0x50B0FB;
                continue;
            }
            0x50B0FB => {
                eax = self.m.r32(esi.wrapping_add(0x334));
                eax = eax | self.m.r32(esi.wrapping_add(0x2D4));
                fl_a = eax; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x34), (eax));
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

    /// WA 0x50b110 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50b110(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50B110, 0);
        let mut pc = 0x50B110u32;
        loop {
            match pc {
            0x50B110 => {
                fl_a = esp; fl_b = 0x3A0;
                esp = esp.wrapping_sub(0x3A0);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                eax = self.m.r32(edi.wrapping_add(0x2C));
                ebp = self.m.r32(eax.wrapping_add(0x528));
                eax = self.m.r32(ebp.wrapping_add(0x20));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                self.m.w32(esp.wrapping_add(0x18), (ecx));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50B140;
                continue;
            }
            0x50B140 => {
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50B153; continue; }
                pc = 0x50B144;
                continue;
            }
            0x50B144 => {
                edx = self.m.r32(ebp.wrapping_add(0x24));
                esi = self.m.r32(edx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = esi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x50B140; continue; }
                pc = 0x50B151;
                continue;
            }
            0x50B151 => {
                pc = 0x50B160;
                continue;
            }
            0x50B153 => {
                fl_a = esi; fl_b = ecx;
                if fl_a == fl_b { pc = 0x50B22E; continue; }
                pc = 0x50B15B;
                continue;
            }
            0x50B15B => {
                pc = 0x50B160;
                continue;
            }
            0x50B160 => {
                ecx = self.m.r32(esi.wrapping_add(0x30));
                eax = 1;
                eax = eax.wrapping_shl((ecx & 0xFF) & 31);
                fl_a = eax; fl_b = 0;
                fl_a = (((eax & 0xFF) & 0xC) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50B1C0; continue; }
                pc = 0x50B16E;
                continue;
            }
            0x50B16E => {
                eax = self.m.r32(edi.wrapping_add(0x84));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x84));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x84)));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                eax = self.m.r32(edi.wrapping_add(0x88));
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x88));
                eax = eax.wrapping_sub(self.m.r32(esi.wrapping_add(0x88)));
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x3B8));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50B1C0; continue; }
                pc = 0x50B1A3;
                continue;
            }
            0x50B1A3 => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50B1B0; continue; }
                pc = 0x50B1AA;
                continue;
            }
            0x50B1AA => {
                fl_a = ecx; fl_b = self.m.r32(esp.wrapping_add(0x14));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50B1C0; continue; }
                pc = 0x50B1B0;
                continue;
            }
            0x50B1B0 => {
                self.m.w32(esp.wrapping_add(0x18), (esi));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                self.m.w32(esp.wrapping_add(0x10), (1));
                pc = 0x50B1C0;
                continue;
            }
            0x50B1C0 => {
                eax = self.m.r32(ebp.wrapping_add(0x20));
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50B1C5;
                continue;
            }
            0x50B1C5 => {
                fl_a = ebx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50B1D8; continue; }
                pc = 0x50B1C9;
                continue;
            }
            0x50B1C9 => {
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                esi = self.m.r32(ecx.wrapping_add(ebx.wrapping_mul(4)));
                let addo = 1;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x50B1C5; continue; }
                pc = 0x50B1D6;
                continue;
            }
            0x50B1D6 => {
                pc = 0x50B160;
                continue;
            }
            0x50B1D8 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x50B160; continue; }
                pc = 0x50B1DC;
                continue;
            }
            0x50B1DC => {
                fl_a = self.m.r32(esp.wrapping_add(0x10)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50B22E; continue; }
                pc = 0x50B1E2;
                continue;
            }
            0x50B1E2 => {
                ecx = self.m.r32(esp.wrapping_add(0x18));
                edx = self.m.r32(ecx);
                edx = self.m.r32(edx.wrapping_add(0xC));
                eax = esp.wrapping_add(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x394; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x7D4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B1FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B1FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B110, 0x50B1FC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50B22E; continue; }
                pc = 0x50B200;
                continue;
            }
            0x50B200 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = self.m.r32(esp.wrapping_add(0x3B4));
                ecx = eax;
                fl_c = ((ecx as u64) >> (32 - 4)) as u32 & 1;
                ecx = ecx.wrapping_shl(4 & 31);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                ecx = ecx.wrapping_sub(eax);
                eax = edx.wrapping_add(ecx.wrapping_mul(4));
                ecx = self.m.r32(edi.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(eax.wrapping_mul(4)).wrapping_add(0x76F4));
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B22E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x50B22E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B110, 0x50B22E);
                pc = 0x50B22E;
                continue;
            }
            0x50B22E => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x3A0;
                esp = esp.wrapping_add(0x3A0);
                fl_a = esp; fl_b = addo;
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50b240 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50b240(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50B240, 0);
        let mut pc = 0x50B240u32;
        loop {
            match pc {
            0x50B240 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x410;
                esp = esp.wrapping_sub(0x410);
                fl_a = self.m.r32(esi.wrapping_add(0x334)) & 0x40000000; fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a == 0 { pc = 0x50B3F4; continue; }
                pc = 0x50B25E;
                continue;
            }
            0x50B25E => {
                eax = self.m.r32(esi.wrapping_add(0x124));
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x120)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x120), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x120)); fl_b = addo;
                eax = self.m.r32(esi.wrapping_add(0x120));
                ecx = self.m.r32(esi.wrapping_add(0x84));
                edx = self.m.r32(esi.wrapping_add(0x88));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax & 0xFFFF0000; fl_b = 0;
                self.m.w32(esp.wrapping_add(0xC), (ecx));
                self.m.w32(esp.wrapping_add(8), (edx));
                if fl_a == 0 { pc = 0x50B3C7; continue; }
                pc = 0x50B291;
                continue;
            }
            0x50B291 => {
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
                edi = edi.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                edi = edi.wrapping_add(0x3C6EF35F);
                fl_a = edi; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x45F0), (edi));
                ebx = self.m.r32(esp.wrapping_add(0xC));
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                edi = ebx.wrapping_add(edi.wrapping_mul(4)).wrapping_sub(0x20000);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x14), (edi));
                edi = self.m.r32(esp.wrapping_add(8));
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                edx = edx & 0xFFFF;
                fl_a = edx; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                edx = edi.wrapping_add(edx.wrapping_mul(4)).wrapping_sub(0x20000);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                self.m.w32(esp.wrapping_add(0x20), (eax));
                eax = self.m.r32(esi.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x10), (0xE0000));
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                self.m.w32(esp.wrapping_add(0x24), (edi));
                self.m.w32(esp.wrapping_add(0x28), (edi));
                self.m.w32(esp.wrapping_add(0x2C), (0x50));
                self.m.w32(esp.wrapping_add(0x30), (edi));
                self.m.w32(esp.wrapping_add(0x34), (0x10000));
                self.m.w32(esp.wrapping_add(0x38), (0x51E));
                eax = self.m.r32(eax.wrapping_add(0x68));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x50B3B0; continue; }
                pc = 0x50B37C;
                continue;
            }
            0x50B37C => {
                ecx = 0x1A;
                pc = 0x50B381;
                continue;
            }
            0x50B381 => {
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = ecx;
                if fl_a != fl_b { pc = 0x50B38B; continue; }
                pc = 0x50B386;
                continue;
            }
            0x50B386 => {
                fl_a = self.m.r32(eax.wrapping_add(8)); fl_b = edi;
                if fl_a == fl_b { pc = 0x50B393; continue; }
                pc = 0x50B38B;
                continue;
            }
            0x50B38B => {
                eax = self.m.r32(eax);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x50B381; continue; }
                pc = 0x50B391;
                continue;
            }
            0x50B391 => {
                pc = 0x50B3B0;
                continue;
            }
            0x50B393 => {
                eax = self.m.r32(eax.wrapping_add(0xC));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x50B3B0; continue; }
                pc = 0x50B39A;
                continue;
            }
            0x50B39A => {
                edx = self.m.r32(eax);
                edx = self.m.r32(edx.wrapping_add(8));
                ecx = esp.wrapping_add(0x10);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x408; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x56; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B3B0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B3B0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B240, 0x50B3B0);
                pc = 0x50B3B0;
                continue;
            }
            0x50B3B0 => {
                eax = 0xFFFF0000;
                let addo = eax;
                { let v = (self.m.r32(esi.wrapping_add(0x120)).wrapping_add(eax)); self.m.w32(esi.wrapping_add(0x120), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x120)); fl_b = addo;
                fl_a = self.m.r32(esi.wrapping_add(0x120)) & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50B291; continue; }
                pc = 0x50B3C7;
                continue;
            }
            0x50B3C7 => {
                eax = self.m.r32(esi.wrapping_add(0x124));
                fl_a = eax; fl_b = 0xCCC;
                eax = eax.wrapping_sub(0xCCC);
                if (fl_a.wrapping_sub(fl_b) as i32) >= 0 { pc = 0x50B3E2; continue; }
                pc = 0x50B3D4;
                continue;
            }
            0x50B3D4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x124), (eax));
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
            0x50B3E2 => {
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50B3EE; continue; }
                pc = 0x50B3E9;
                continue;
            }
            0x50B3E9 => {
                eax = 0x10000;
                pc = 0x50B3EE;
                continue;
            }
            0x50B3EE => {
                self.m.w32(esi.wrapping_add(0x124), (eax));
                pc = 0x50B3F4;
                continue;
            }
            0x50B3F4 => {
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

    /// HandleMessage (vtable slot 2; the viewer's render message 3)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50b400(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50B400, 0);
        let mut pc = 0x50B400u32;
        loop {
            match pc {
            0x50B400 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp & 0xFFFFFFF8;
                fl_a = esp; fl_b = 0;
                fl_a = esp; fl_b = 0x41C;
                esp = esp.wrapping_sub(0x41C);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = ecx;
                fl_a = self.m.r32(ebx.wrapping_add(0x100)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx.wrapping_add(0x2E8);
                if fl_a == fl_b { pc = 0x50B426; continue; }
                pc = 0x50B420;
                continue;
            }
            0x50B420 => {
                edi = ebx.wrapping_add(0x334);
                pc = 0x50B426;
                continue;
            }
            0x50B426 => {
                esi = self.m.r32(ebp.wrapping_add(0xC));
                eax = esi.wrapping_sub(2);
                fl_a = eax; fl_b = 0x7C;
                if fl_a > fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B435;
                continue;
            }
            0x50B435 => {
                eax = (self.m.r8(eax.wrapping_add(0x50BF08)) as u32);
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x50BEE4));
                continue;
            }
            0x50B443 => {
                ecx = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ecx);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x130));
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B454;
                continue;
            }
            0x50B454 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = 1;
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B461;
                continue;
            }
            0x50B461 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = esi; fl_b = 0x2D;
                esi = esi.wrapping_sub(0x2D);
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1D;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50B492; continue; }
                pc = 0x50B473;
                continue;
            }
            0x50B473 => {
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = esi & 0xB60;
                fl_a = esi; fl_b = 0;
                let addo = 0xFFFFFA50;
                esi = esi.wrapping_add(0xFFFFFA50);
                fl_a = esi; fl_b = addo;
                let addo = esi;
                { let v = (self.m.r32(ebx.wrapping_add(0x398)).wrapping_add(esi)); self.m.w32(ebx.wrapping_add(0x398), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x398)); fl_b = addo;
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
            0x50B492 => {
                fl_a = 0; fl_b = esi;
                esi = 0u32.wrapping_sub(esi);
                esi = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                esi = esi & 0xB60;
                fl_a = esi; fl_b = 0;
                let addo = 0xFFFFFA50;
                esi = esi.wrapping_add(0xFFFFFA50);
                fl_a = esi; fl_b = addo;
                let addo = self.m.r32(ebx.wrapping_add(0x3CC));
                esi = esi.wrapping_add(self.m.r32(ebx.wrapping_add(0x3CC)));
                fl_a = esi; fl_b = addo;
                fl_a = esi; fl_b = 0xFFFFFA50;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50B4C4; continue; }
                pc = 0x50B4B0;
                continue;
            }
            0x50B4B0 => {
                esi = 0xFFFFFA50;
                self.m.w32(ebx.wrapping_add(0x3CC), (esi));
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
            0x50B4C4 => {
                fl_a = esi; fl_b = 0x5B0;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50B4D1; continue; }
                pc = 0x50B4CC;
                continue;
            }
            0x50B4CC => {
                esi = 0x5B0;
                pc = 0x50B4D1;
                continue;
            }
            0x50B4D1 => {
                self.m.w32(ebx.wrapping_add(0x3CC), (esi));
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
            0x50B4E0 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(edx);
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x130));
                ecx = self.m.r32(ebx.wrapping_add(0x88));
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B4F7;
                continue;
            }
            0x50B4F7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B504;
                continue;
            }
            0x50B504 => {
                edx = 3;
                fl_a = self.m.r32(ebx.wrapping_add(0x330)); fl_b = edx;
                if fl_a != fl_b { pc = 0x50B557; continue; }
                pc = 0x50B511;
                continue;
            }
            0x50B511 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x36C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50B557; continue; }
                pc = 0x50B51A;
                continue;
            }
            0x50B51A => {
                eax = self.m.r32(ebx.wrapping_add(0x394));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50B534; continue; }
                pc = 0x50B524;
                continue;
            }
            0x50B524 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B52B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50af40(&mut r) { self.gen_bt.push(0x50B52B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B52B);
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
            0x50B534 => {
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x50B557; continue; }
                pc = 0x50B539;
                continue;
            }
            0x50B539 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50B557; continue; }
                pc = 0x50B547;
                continue;
            }
            0x50B547 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B54E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50b020(&mut r) { self.gen_bt.push(0x50B54E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B54E);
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
            0x50B557 => {
                eax = self.m.r32(ebx.wrapping_add(0x32C));
                fl_a = eax; fl_b = 1;
                if fl_a != fl_b { pc = 0x50B5C2; continue; }
                pc = 0x50B562;
                continue;
            }
            0x50B562 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x210)); fl_b = edx;
                edx = self.m.r32(ebx);
                eax = self.m.r32(edx.wrapping_add(0x38));
                ecx = ebx;
                if fl_a != fl_b { pc = 0x50B57E; continue; }
                pc = 0x50B571;
                continue;
            }
            0x50B571 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B575);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B575); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B575);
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
            0x50B57E => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B582);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B582); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B582);
                fl_a = self.m.r32(ebx.wrapping_add(0x210)); fl_b = 1;
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B58F;
                continue;
            }
            0x50B58F => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                fl_a = self.m.r32(edx.wrapping_add(0xD778)); fl_b = 0x1F0;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50BED8; continue; }
                pc = 0x50B5A5;
                continue;
            }
            0x50B5A5 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x180)); fl_b = 0x41;
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B5B2;
                continue;
            }
            0x50B5B2 => {
                self.m.w8(ebx.wrapping_add(0x3D4), (1) as u8);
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
            0x50B5C2 => {
                fl_a = eax; fl_b = 2;
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B5CB;
                continue;
            }
            0x50B5CB => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x314), (eax));
                self.m.w32(ebx.wrapping_add(0x32C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B5E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x50B5E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B5E1);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 0x1F4;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x50B5ED)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(ebx.wrapping_add(0x37C), (edx));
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
            0x50B5FE => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(esi);
                fl_a = edx; fl_b = self.m.r32(ebx.wrapping_add(0x130));
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B60F;
                continue;
            }
            0x50B60F => {
                fl_a = self.m.r32(ebx.wrapping_add(0x330)); fl_b = 3;
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50B61C;
                continue;
            }
            0x50B61C => {
                edx = self.m.r32(esi.wrapping_add(4));
                fl_a = edx & edx; fl_b = 0;
                if (fl_a as i32) >= 0 { pc = 0x50B636; continue; }
                pc = 0x50B623;
                continue;
            }
            0x50B623 => {
                self.m.w32(ebx.wrapping_add(0x37C), (0x7FFFFFFF));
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
            0x50B636 => {
                ecx = self.m.r32(ebx.wrapping_add(0x37C));
                eax = ecx;
                eax = eax.wrapping_mul(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = self.m.r32(esi.wrapping_add(8)) as i32 as i64; if d == 0 { return Err(Gap::Insn(0x50B642)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x37C), (eax));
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
            0x50B656 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = self.m.r32(ecx.wrapping_add(0xD778)); fl_b = 0x1D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50B67B; continue; }
                pc = 0x50B665;
                continue;
            }
            0x50B665 => {
                edx = self.m.r32(ebx.wrapping_add(0x3CC));
                let addo = edx;
                { let v = (self.m.r32(ebx.wrapping_add(0x398)).wrapping_add(edx)); self.m.w32(ebx.wrapping_add(0x398), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x398)); fl_b = addo;
                self.m.w32(ebx.wrapping_add(0x3CC), (0));
                pc = 0x50B67B;
                continue;
            }
            0x50B67B => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B68F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50B68F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B68F);
                eax = self.m.r32(ebx.wrapping_add(0x84));
                ecx = self.m.r32(ebx.wrapping_add(0x88));
                esi = ebx;
                self.m.w32(esp.wrapping_add(0x10), (eax));
                self.m.w32(esp.wrapping_add(0x14), (ecx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B6AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50b240(&mut r) { self.gen_bt.push(0x50B6AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B6AA);
                eax = self.m.r32(edi.wrapping_add(8));
                fl_a = eax; fl_b = 4;
                eax = eax.wrapping_sub(4);
                if fl_a == fl_b { pc = 0x50B6ED; continue; }
                pc = 0x50B6B2;
                continue;
            }
            0x50B6B2 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a == fl_b { pc = 0x50B6CE; continue; }
                pc = 0x50B6B7;
                continue;
            }
            0x50B6B7 => {
                fl_a = eax; fl_b = 1;
                eax = eax.wrapping_sub(1);
                if fl_a != fl_b { pc = 0x50B70A; continue; }
                pc = 0x50B6BC;
                continue;
            }
            0x50B6BC => {
                ecx = self.m.r32(ebx.wrapping_add(0x128));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x50B6FD;
                continue;
            }
            0x50B6CE => {
                ecx = self.m.r32(ebx.wrapping_add(0x128));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (4 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (4 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                ecx = edx;
                fl_c = (ecx >> (31 - 1)) & 1;
                ecx = (ecx >> (0x1F & 31));
                fl_a = ecx; fl_b = 0;
                let addo = edx;
                ecx = ecx.wrapping_add(edx);
                fl_a = ecx; fl_b = addo;
                let addo = ecx;
                { let v = (self.m.r32(ebx.wrapping_add(0x3E8)).wrapping_add(ecx)); self.m.w32(ebx.wrapping_add(0x3E8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x3E8)); fl_b = addo;
                pc = 0x50B70A;
                continue;
            }
            0x50B6ED => {
                ecx = self.m.r32(ebx.wrapping_add(0x128));
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                pc = 0x50B6FD;
                continue;
            }
            0x50B6FD => {
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                let addo = eax;
                { let v = (self.m.r32(ebx.wrapping_add(0x3E8)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x3E8), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x3E8)); fl_b = addo;
                pc = 0x50B70A;
                continue;
            }
            0x50B70A => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B711);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x50B711); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B711);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50B792; continue; }
                pc = 0x50B715;
                continue;
            }
            0x50B715 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50B792; continue; }
                pc = 0x50B71E;
                continue;
            }
            0x50B71E => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50B792; continue; }
                pc = 0x50B727;
                continue;
            }
            0x50B727 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B72F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x50B72F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B72F);
                ecx = self.m.r32(ebx.wrapping_add(0x30C));
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                ecx = ecx.wrapping_mul(eax);
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                fl_c = (((edx as i32) >> (5 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (5 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                esi = edx;
                fl_c = (esi >> (31 - 1)) & 1;
                esi = (esi >> (0x1F & 31));
                fl_a = esi; fl_b = 0;
                let addo = edx;
                esi = esi.wrapping_add(edx);
                fl_a = esi; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B75E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x50B75E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B75E);
                ecx = self.m.r32(ebx.wrapping_add(0x30C));
                fl_c = (eax >> (8 - 1)) & 1;
                eax = (eax >> (8 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 0x8000;
                eax = eax.wrapping_sub(0x8000);
                ecx = ecx.wrapping_mul(eax);
                edi = self.m.r32(ebx);
                eax = 0x51EB851F;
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
                edx = self.m.r32(edi.wrapping_add(0x44));
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B792);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B792); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B792);
                pc = 0x50B792;
                continue;
            }
            0x50B792 => {
                eax = self.m.r32(ebx.wrapping_add(0x94));
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = edi;
                self.m.w32(esp.wrapping_add(0x1C), (eax));
                if fl_a != fl_b { pc = 0x50B8E9; continue; }
                pc = 0x50B7AA;
                continue;
            }
            0x50B7AA => {
                eax = self.m.r32(ebx.wrapping_add(0x37C));
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x50B85E; continue; }
                pc = 0x50B7B8;
                continue;
            }
            0x50B7B8 => {
                let addo = 0xFFFFFFEC;
                eax = eax.wrapping_add(0xFFFFFFEC);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = edi;
                self.m.w32(ebx.wrapping_add(0x37C), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50B7D2; continue; }
                pc = 0x50B7C5;
                continue;
            }
            0x50B7C5 => {
                esi = ebx;
                self.m.w32(ebx.wrapping_add(0x37C), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B7D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508c10(&mut r) { self.gen_bt.push(0x50B7D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B7D2);
                pc = 0x50B7D2;
                continue;
            }
            0x50B7D2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x37C)); fl_b = 0x320;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50B8E9; continue; }
                pc = 0x50B7E2;
                continue;
            }
            0x50B7E2 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x164)); fl_b = edi;
                if fl_a == fl_b { pc = 0x50B8E9; continue; }
                pc = 0x50B7EE;
                continue;
            }
            0x50B7EE => {
                fl_a = self.m.r32(ebx.wrapping_add(0x150)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50B8E9; continue; }
                pc = 0x50B7FA;
                continue;
            }
            0x50B7FA => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                edx = self.m.r32(ecx.wrapping_add(0x24));
                eax = self.m.r32(edx.wrapping_add(0xD778));
                fl_a = eax; fl_b = 0x23;
                esi = 3;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50B82A; continue; }
                pc = 0x50B810;
                continue;
            }
            0x50B810 => {
                fl_a = eax; fl_b = 0x2C;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50B825; continue; }
                pc = 0x50B815;
                continue;
            }
            0x50B815 => {
                eax = self.m.r32(ebx.wrapping_add(0x2EC));
                fl_a = eax; fl_b = 0x32;
                if fl_a == fl_b { pc = 0x50B825; continue; }
                pc = 0x50B820;
                continue;
            }
            0x50B820 => {
                fl_a = eax; fl_b = 0x38;
                if fl_a != fl_b { pc = 0x50B82A; continue; }
                pc = 0x50B825;
                continue;
            }
            0x50B825 => {
                esi = 4;
                pc = 0x50B82A;
                continue;
            }
            0x50B82A => {
                eax = self.m.r32(ebx.wrapping_add(0x174));
                let addo = eax;
                eax = eax.wrapping_add(eax);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B838);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f320(&mut r) { self.gen_bt.push(0x50B838); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B838);
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                eax = eax & 0xFF;
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                { let n = ((edx as u64) << 32) | eax as u64; let d = esi as u64; if d == 0 { return Err(Gap::Insn(0x50B842)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                eax = ebx;
                ecx = self.m.r32(edx.wrapping_mul(4).wrapping_add(0x6AD288));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B853);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50b110(&mut r) { self.gen_bt.push(0x50B853); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B853);
                self.m.w32(ebx.wrapping_add(0x164), (edi));
                pc = 0x50B8E9;
                continue;
            }
            0x50B85E => {
                esi = self.m.r32(ebx.wrapping_add(0x380));
                fl_a = esi; fl_b = edi;
                if fl_a == fl_b { pc = 0x50B8BB; continue; }
                pc = 0x50B868;
                continue;
            }
            0x50B868 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x320)); fl_b = edi;
                if fl_a == fl_b { pc = 0x50B87B; continue; }
                pc = 0x50B870;
                continue;
            }
            0x50B870 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B877);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x50B877); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B877);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50B8E9; continue; }
                pc = 0x50B87B;
                continue;
            }
            0x50B87B => {
                eax = esi.wrapping_sub(0x14);
                fl_a = eax; fl_b = edi;
                self.m.w32(ebx.wrapping_add(0x380), (eax));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50B88E; continue; }
                pc = 0x50B888;
                continue;
            }
            0x50B888 => {
                self.m.w32(ebx.wrapping_add(0x380), (edi));
                pc = 0x50B88E;
                continue;
            }
            0x50B88E => {
                fl_a = self.m.r32(ebx.wrapping_add(0x384)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50B8AD; continue; }
                pc = 0x50B896;
                continue;
            }
            0x50B896 => {
                edx = self.m.r32(ebx.wrapping_add(0x324));
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B8AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x50B8AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B8AD);
                pc = 0x50B8AD;
                continue;
            }
            0x50B8AD => {
                self.m.w32(ebx.wrapping_add(0x384), (1));
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50B8E9;
                continue;
            }
            0x50B8BB => {
                fl_a = self.m.r32(ebx.wrapping_add(0x330)); fl_b = 3;
                if fl_a != fl_b { pc = 0x50B8DE; continue; }
                pc = 0x50B8C4;
                continue;
            }
            0x50B8C4 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x36C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x50B8DE; continue; }
                pc = 0x50B8CC;
                continue;
            }
            0x50B8CC => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = 1;
                if fl_a != fl_b { pc = 0x50B8DE; continue; }
                pc = 0x50B8D5;
                continue;
            }
            0x50B8D5 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B8DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50b020(&mut r) { self.gen_bt.push(0x50B8DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B8DC);
                pc = 0x50B8E9;
                continue;
            }
            0x50B8DE => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B8E9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B8E9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B8E9);
                pc = 0x50B8E9;
                continue;
            }
            0x50B8E9 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x77C0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = eax;
                eax = self.m.r32(esp.wrapping_add(0x10));
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_c = (((edx as i32) >> (1 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (1 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = self.m.r32(ecx.wrapping_add(0x77CC));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50B91A; continue; }
                pc = 0x50B90F;
                continue;
            }
            0x50B90F => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B91A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B91A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B91A);
                pc = 0x50B91A;
                continue;
            }
            0x50B91A => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = edi;
                edi = self.m.r32(esp.wrapping_add(0x14));
                if fl_a == fl_b { pc = 0x50B932; continue; }
                pc = 0x50B926;
                continue;
            }
            0x50B926 => {
                ecx = self.m.r32(esp.wrapping_add(0x10));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B932);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547e70(&mut r) { self.gen_bt.push(0x50B932); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B932);
                pc = 0x50B932;
                continue;
            }
            0x50B932 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50B94C; continue; }
                pc = 0x50B93C;
                continue;
            }
            0x50B93C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = 1;
                if fl_a != fl_b { pc = 0x50B94C; continue; }
                pc = 0x50B945;
                continue;
            }
            0x50B945 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B94C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50b020(&mut r) { self.gen_bt.push(0x50B94C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B94C);
                pc = 0x50B94C;
                continue;
            }
            0x50B94C => {
                eax = self.m.r32(ebx.wrapping_add(0x330));
                fl_a = eax; fl_b = 2;
                if fl_a == fl_b { pc = 0x50B95C; continue; }
                pc = 0x50B957;
                continue;
            }
            0x50B957 => {
                fl_a = eax; fl_b = 5;
                if fl_a != fl_b { pc = 0x50B983; continue; }
                pc = 0x50B95C;
                continue;
            }
            0x50B95C => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B963);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb580(&mut r) { self.gen_bt.push(0x50B963); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B963);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50B983; continue; }
                pc = 0x50B967;
                continue;
            }
            0x50B967 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x35C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50B983; continue; }
                pc = 0x50B96F;
                continue;
            }
            0x50B96F => {
                fl_a = (((self.m.r8(ebx.wrapping_add(0x344)) as u32) & 8) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x50B983; continue; }
                pc = 0x50B978;
                continue;
            }
            0x50B978 => {
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(0x38));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B983);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50B983); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B983);
                pc = 0x50B983;
                continue;
            }
            0x50B983 => {
                ecx = self.m.r32(ebx.wrapping_add(0x100));
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                ecx = ecx & 0x80;
                fl_a = ecx; fl_b = 0;
                let addo = self.m.r32(edx.wrapping_add(0x5E4));
                ecx = ecx.wrapping_add(self.m.r32(edx.wrapping_add(0x5E4)));
                fl_a = ecx; fl_b = addo;
                self.m.w32(esp.wrapping_add(0x18), (eax));
                fl_a = eax; fl_b = ecx;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50BA53; continue; }
                pc = 0x50B9AD;
                continue;
            }
            0x50B9AD => {
                eax = self.m.r32(ebx.wrapping_add(0x330));
                fl_a = eax; fl_b = 5;
                if fl_a > fl_b { pc = 0x50B9FE; continue; }
                pc = 0x50B9B8;
                continue;
            }
            0x50B9B8 => {
                pc = self.m.r32(eax.wrapping_mul(4).wrapping_add(0x50BF88));
                continue;
            }
            0x50B9BF => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50B9DB; continue; }
                pc = 0x50B9C7;
                continue;
            }
            0x50B9C7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x2D4)) & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x50B9DB; continue; }
                pc = 0x50B9D3;
                continue;
            }
            0x50B9D3 => {
                self.m.w32(ebx.wrapping_add(0x330), (esi));
                pc = 0x50B9FE;
                continue;
            }
            0x50B9DB => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B9E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50aba0(&mut r) { self.gen_bt.push(0x50B9E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B9E2);
                pc = 0x50B9FE;
                continue;
            }
            0x50B9E4 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B9EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a720(&mut r) { self.gen_bt.push(0x50B9EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B9EB);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50B9FE;
                continue;
            }
            0x50B9EF => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B9F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a7e0(&mut r) { self.gen_bt.push(0x50B9F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B9F6);
                pc = 0x50B9FE;
                continue;
            }
            0x50B9F8 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50B9FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50a430(&mut r) { self.gen_bt.push(0x50B9FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50B9FE);
                pc = 0x50B9FE;
                continue;
            }
            0x50B9FE => {
                eax = self.m.r32(ebx.wrapping_add(0x130));
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x50BA41; continue; }
                pc = 0x50BA08;
                continue;
            }
            0x50BA08 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x32C)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50BA41; continue; }
                pc = 0x50BA10;
                continue;
            }
            0x50BA10 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = eax.wrapping_mul(0x51C);
                fl_a = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(1)).wrapping_add(0x4620)); fl_b = esi;
                if fl_a != fl_b { pc = 0x50BA41; continue; }
                pc = 0x50BA22;
                continue;
            }
            0x50BA22 => {
                eax = 0xBB8;
                fl_a = self.m.r32(ebx.wrapping_add(0x37C)); fl_b = eax;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50BA35; continue; }
                pc = 0x50BA2F;
                continue;
            }
            0x50BA2F => {
                self.m.w32(ebx.wrapping_add(0x37C), (eax));
                pc = 0x50BA35;
                continue;
            }
            0x50BA35 => {
                self.m.w32(ebx.wrapping_add(0x314), (esi));
                self.m.w32(ebx.wrapping_add(0x32C), (esi));
                pc = 0x50BA41;
                continue;
            }
            0x50BA41 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x44)); fl_b = esi;
                if fl_a == fl_b { pc = 0x50BA73; continue; }
                pc = 0x50BA46;
                continue;
            }
            0x50BA46 => {
                edx = self.m.r32(esp.wrapping_add(0x10));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BA53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_509ac0(&mut r) { self.gen_bt.push(0x50BA53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BA53);
                pc = 0x50BA53;
                continue;
            }
            0x50BA53 => {
                edx = 0xC;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BA5F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x50BA5F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BA5F);
                eax = self.m.r32(ebx);
                edx = self.m.r32(eax.wrapping_add(4));
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                let tgt = edx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BA6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x50BA6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BA6A);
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
            0x50BA73 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x100)); fl_b = esi;
                edi = ebx.wrapping_add(0x2F4);
                if fl_a == fl_b { pc = 0x50BA87; continue; }
                pc = 0x50BA81;
                continue;
            }
            0x50BA81 => {
                edi = ebx.wrapping_add(0x340);
                pc = 0x50BA87;
                continue;
            }
            0x50BA87 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50BB8A; continue; }
                pc = 0x50BA94;
                continue;
            }
            0x50BA94 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50BB8A; continue; }
                pc = 0x50BAA1;
                continue;
            }
            0x50BAA1 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50BB8A; continue; }
                pc = 0x50BAB4;
                continue;
            }
            0x50BAB4 => {
                ecx = self.m.r32(edi.wrapping_add(4));
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                eax = 0x51EB851F;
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
                { let v = (self.m.r32(ebx.wrapping_add(0x114)).wrapping_add(eax)); self.m.w32(ebx.wrapping_add(0x114), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x114)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x114)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50BC0F; continue; }
                pc = 0x50BAE1;
                continue;
            }
            0x50BAE1 => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x45F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (ecx));
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x45F0));
                esi = esi.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                esi = esi.wrapping_add(0x3C6EF35F);
                fl_a = esi; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x45F0), (esi));
                edx = self.m.r32(edi.wrapping_add(8));
                edx = edx.wrapping_mul(0x147A);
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
                edx = self.m.r32(edi);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esp.wrapping_add(0x18));
                { let v = 0x10000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = ecx; fl_b = 0x8000;
                ecx = ecx.wrapping_sub(0x8000);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x24));
                esi = esi & 0xFFFF;
                fl_a = esi; fl_b = 0;
                fl_a = esi; fl_b = 0x8000;
                esi = esi.wrapping_sub(0x8000);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x80000;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BB6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547c30(&mut r) { self.gen_bt.push(0x50BB6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BB6B);
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(ebx.wrapping_add(0x114)).wrapping_add(0xFFFF0000)); self.m.w32(ebx.wrapping_add(0x114), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x114)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x114)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50BAE1; continue; }
                pc = 0x50BB85;
                continue;
            }
            0x50BB85 => {
                pc = 0x50BC0F;
                continue;
            }
            0x50BB8A => {
                edi = self.m.r32(edi.wrapping_add(0xC));
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                eax = 0x51EB851F;
                { let p = (eax as i32 as i64) * (edi as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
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
                let addo = ecx;
                { let v = (self.m.r32(ebx.wrapping_add(0x114)).wrapping_add(ecx)); self.m.w32(ebx.wrapping_add(0x114), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x114)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x114)); fl_b = 0x10000;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50BC0F; continue; }
                pc = 0x50BBB3;
                continue;
            }
            0x50BBB3 => {
                edi = self.m.r32(esp.wrapping_add(0x10));
                pc = 0x50BBC0;
                continue;
            }
            0x50BBC0 => {
                ecx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x45F0));
                eax = eax.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                eax = eax.wrapping_add(0x3C6EF35F);
                fl_a = eax; fl_b = addo;
                self.m.w32(ecx.wrapping_add(0x45F0), (eax));
                fl_c = (eax >> (16 - 1)) & 1;
                eax = (eax >> (0x10 & 31));
                fl_a = eax; fl_b = 0;
                edx = 0;
                fl_a = 0; fl_b = 0;
                ecx = 3;
                { let n = ((edx as u64) << 32) | eax as u64; let d = ecx as u64; if d == 0 { return Err(Gap::Insn(0x50BBE4)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                eax = edi;
                esi = ebx;
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BBF9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5472c0(&mut r) { self.gen_bt.push(0x50BBF9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BBF9);
                let addo = 0xFFFF0000;
                { let v = (self.m.r32(ebx.wrapping_add(0x114)).wrapping_add(0xFFFF0000)); self.m.w32(ebx.wrapping_add(0x114), v); }
                fl_a = self.m.r32(ebx.wrapping_add(0x114)); fl_b = addo;
                fl_a = self.m.r32(ebx.wrapping_add(0x114)); fl_b = 0x10000;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50BBC0; continue; }
                pc = 0x50BC0F;
                continue;
            }
            0x50BC0F => {
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebx.wrapping_add(0xA4)); fl_b = edi;
                if fl_a == fl_b { pc = 0x50BC51; continue; }
                pc = 0x50BC19;
                continue;
            }
            0x50BC19 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x10C)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50BC45; continue; }
                pc = 0x50BC21;
                continue;
            }
            0x50BC21 => {
                eax = self.m.r32(esp.wrapping_add(0x1C));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                eax = eax ^ edx;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_a = eax; fl_b = 0x10000;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50BC45; continue; }
                pc = 0x50BC31;
                continue;
            }
            0x50BC31 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x10000;
                { let v = 0x39; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BC43);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fdfe0(&mut r) { self.gen_bt.push(0x50BC43); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BC43);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50BC45;
                continue;
            }
            0x50BC45 => {
                self.m.w32(ebx.wrapping_add(0x10C), (1));
                pc = 0x50BC57;
                continue;
            }
            0x50BC51 => {
                self.m.w32(ebx.wrapping_add(0x10C), (edi));
                pc = 0x50BC57;
                continue;
            }
            0x50BC57 => {
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BC5E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508bc0(&mut r) { self.gen_bt.push(0x50BC5E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BC5E);
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BC65);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5088d0(&mut r) { self.gen_bt.push(0x50BC65); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BC65);
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = edi;
                if fl_a == fl_b { pc = 0x50BC91; continue; }
                pc = 0x50BC6D;
                continue;
            }
            0x50BC6D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x110)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50BC91; continue; }
                pc = 0x50BC75;
                continue;
            }
            0x50BC75 => {
                self.m.w32(ebx.wrapping_add(0x32C), (edi));
                self.m.w32(ebx.wrapping_add(0x34), (0x400000));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BC87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508c10(&mut r) { self.gen_bt.push(0x50BC87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BC87);
                self.m.w32(ebx.wrapping_add(0x110), (1));
                pc = 0x50BC91;
                continue;
            }
            0x50BC91 => {
                edx = 0xC;
                esi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BC9D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547ed0(&mut r) { self.gen_bt.push(0x50BC9D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BC9D);
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(esp.wrapping_add(0x10));
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x779C));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50BCF6; continue; }
                pc = 0x50BCAC;
                continue;
            }
            0x50BCAC => {
                fl_a = ecx; fl_b = self.m.r32(eax.wrapping_add(0x77A0));
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50BCF6; continue; }
                pc = 0x50BCB4;
                continue;
            }
            0x50BCB4 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                fl_a = edx; fl_b = self.m.r32(eax.wrapping_add(0x77A4));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50BCFA; continue; }
                pc = 0x50BCC0;
                continue;
            }
            0x50BCC0 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = edi;
                if fl_a == fl_b { pc = 0x50BCDF; continue; }
                pc = 0x50BCC8;
                continue;
            }
            0x50BCC8 => {
                { let v = 0xA; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BCD0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50BCD0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BCD0);
                self.m.w32(ebx.wrapping_add(0x388), (edi));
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
            0x50BCDF => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BCE7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50BCE7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BCE7);
                self.m.w32(ebx.wrapping_add(0x388), (edi));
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
            0x50BCF6 => {
                edx = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x50BCFA;
                continue;
            }
            0x50BCFA => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50BCC8; continue; }
                pc = 0x50BD02;
                continue;
            }
            0x50BD02 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BD0A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_547d10(&mut r) { self.gen_bt.push(0x50BD0A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BD0A);
                self.m.w32(ebx.wrapping_add(0x388), (edi));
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
            0x50BD19 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BD20);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508b90(&mut r) { self.gen_bt.push(0x50BD20); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BD20);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50BD34; continue; }
                pc = 0x50BD24;
                continue;
            }
            0x50BD24 => {
                edx = self.m.r32(ebx.wrapping_add(0x3E4));
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BD34);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508b50(&mut r) { self.gen_bt.push(0x50BD34); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BD34);
                pc = 0x50BD34;
                continue;
            }
            0x50BD34 => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BD3B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5088a0(&mut r) { self.gen_bt.push(0x50BD3B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BD3B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x50BED8; continue; }
                pc = 0x50BD43;
                continue;
            }
            0x50BD43 => {
                eax = self.m.r32(ebx.wrapping_add(0x3E0));
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BD53);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508930(&mut r) { self.gen_bt.push(0x50BD53); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BD53);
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
            0x50BD5C => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                edi = 1;
                if fl_a == fl_b { pc = 0x50BD6D; continue; }
                pc = 0x50BD67;
                continue;
            }
            0x50BD67 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x48)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50BD75; continue; }
                pc = 0x50BD6D;
                continue;
            }
            0x50BD6D => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50BD84; continue; }
                pc = 0x50BD75;
                continue;
            }
            0x50BD75 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = edi;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = (eax & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BD84);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5003d0(&mut r) { self.gen_bt.push(0x50BD84); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BD84);
                pc = 0x50BD84;
                continue;
            }
            0x50BD84 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50BDA2; continue; }
                pc = 0x50BD8D;
                continue;
            }
            0x50BD8D => {
                eax = self.m.r32(ebx.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x8CEC));
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(0x84));
                ecx = ecx.wrapping_sub(self.m.r32(ebx.wrapping_add(0x84)));
                let addo = ecx;
                { let v = (self.m.r32(eax.wrapping_add(0x7EA0)).wrapping_add(ecx)); self.m.w32(eax.wrapping_add(0x7EA0), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x7EA0)); fl_b = addo;
                pc = 0x50BDA2;
                continue;
            }
            0x50BDA2 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BDA8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5091a0(&mut r) { self.gen_bt.push(0x50BDA8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BDA8);
                fl_a = self.m.r32(ebx.wrapping_add(0x110)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50BDB7; continue; }
                pc = 0x50BDB1;
                continue;
            }
            0x50BDB1 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BDB7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_508f90(&mut r) { self.gen_bt.push(0x50BDB7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BDB7);
                pc = 0x50BDB7;
                continue;
            }
            0x50BDB7 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x3C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50BDC3; continue; }
                pc = 0x50BDBD;
                continue;
            }
            0x50BDBD => {
                fl_a = self.m.r32(ebx.wrapping_add(0x48)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50BDCB; continue; }
                pc = 0x50BDC3;
                continue;
            }
            0x50BDC3 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = edi;
                if fl_a != fl_b { pc = 0x50BDD2; continue; }
                pc = 0x50BDCB;
                continue;
            }
            0x50BDCB => {
                eax = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BDD2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_500630(&mut r) { self.gen_bt.push(0x50BDD2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BDD2);
                pc = 0x50BDD2;
                continue;
            }
            0x50BDD2 => {
                edx = self.m.r32(ebp.wrapping_add(0x14));
                eax = self.m.r32(ebp.wrapping_add(0x10));
                ecx = self.m.r32(ebp.wrapping_add(8));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BDE6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50BDE6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BDE6);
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
            0x50BDEF => {
                edx = self.m.r32(ebx.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x4E;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50BE31; continue; }
                pc = 0x50BDFE;
                continue;
            }
            0x50BDFE => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD99F)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a != fl_b { pc = 0x50BE31; continue; }
                pc = 0x50BE07;
                continue;
            }
            0x50BE07 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x308)); fl_b = 0;
                if fl_a == fl_b { pc = 0x50BED8; continue; }
                pc = 0x50BE14;
                continue;
            }
            0x50BE14 => {
                eax = self.m.r32(ebp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                edx = self.m.r32(ebp.wrapping_add(8));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BE28);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50BE28); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BE28);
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
            0x50BE31 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x308)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50BE47; continue; }
                pc = 0x50BE3A;
                continue;
            }
            0x50BE3A => {
                fl_a = (((self.m.r8(eax.wrapping_add(0xD99F)) as u32)) & 0xFF); fl_b = ((0) & 0xFF);
                if fl_a == fl_b { pc = 0x50BED8; continue; }
                pc = 0x50BE47;
                continue;
            }
            0x50BE47 => {
                esi = self.m.r32(ebp.wrapping_add(0x14));
                edx = self.m.r32(ebp.wrapping_add(0xC));
                ecx = 0x102;
                edi = esp.wrapping_add(0x20);
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                ecx = self.m.r32(ebp.wrapping_add(0x10));
                eax = esp.wrapping_add(0x20);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ebp.wrapping_add(8));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esp.wrapping_add(0x44), (0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BE75);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4ff280(&mut r) { self.gen_bt.push(0x50BE75); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50B400, 0x50BE75);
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
            0x50BE7E => {
                eax = 3;
                fl_a = self.m.r32(edi.wrapping_add(8)); fl_b = eax;
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50BE88;
                continue;
            }
            0x50BE88 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x330)); fl_b = eax;
                if fl_a != fl_b { pc = 0x50BEA2; continue; }
                pc = 0x50BE90;
                continue;
            }
            0x50BE90 => {
                fl_a = self.m.r32(ebx.wrapping_add(0xB0)); fl_b = 0;
                if fl_a != fl_b { pc = 0x50BED8; continue; }
                pc = 0x50BE99;
                continue;
            }
            0x50BE99 => {
                fl_a = self.m.r32(ebx.wrapping_add(0x394)); fl_b = 1;
                if fl_a == fl_b { pc = 0x50BED8; continue; }
                pc = 0x50BEA2;
                continue;
            }
            0x50BEA2 => {
                eax = self.m.r32(ebx.wrapping_add(0x90));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = eax;
                ecx = ecx ^ edx;
                fl_a = ecx; fl_b = 0;
                fl_a = ecx; fl_b = edx;
                ecx = ecx.wrapping_sub(edx);
                eax = 0x51EB851F;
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
                edx = self.m.r32(ebx.wrapping_add(0x3E8));
                eax = ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0xCCC);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebx.wrapping_add(0x3E8), (eax));
                pc = 0x50BED8;
                continue;
            }
            0x50BED8 => {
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

    /// WA 0x50bfa0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50bfa0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50BFA0, 0);
        let mut pc = 0x50BFA0u32;
        loop {
            match pc {
            0x50BFA0 => {
                eax = self.m.r32(ecx.wrapping_add(0x130));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x50bfb0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_50bfb0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x50BFB0, 0);
        let mut pc = 0x50BFB0u32;
        loop {
            match pc {
            0x50BFB0 => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x60B728; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_a = esp; fl_b = 0x14;
                esp = esp.wrapping_sub(0x14);
                eax = self.m.r32(esp.wrapping_add(0x28));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0x2C));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 3; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50BFDF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fed50(&mut r) { self.gen_bt.push(0x50BFDF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50BFDF);
                edx = self.m.r32(esp.wrapping_add(0x3C));
                esi = self.m.r32(esp.wrapping_add(0x44));
                edx = edx.wrapping_mul(0xBB8);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x2C), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(ebp, (0x6644C8));
                self.m.w32(ebp.wrapping_add(0x20), (0x12));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                self.m.w32(esp.wrapping_add(0x14), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x768)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                edi = ebp.wrapping_add(0x110);
                eax = (eax & !0xFF) | ((((fl_a as u8 as i8) < (fl_b as u8 as i8)) as u32) & 0xFF);
                ecx = 0xA;
                self.m.w32(esp.wrapping_add(0x18), (edx));
                self.m.w32(ebp.wrapping_add(0x138), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let n = ecx.wrapping_mul(4); if edi != esi && edi.wrapping_sub(esi) < n { while ecx != 0 { let v = self.m.r32(esi); self.m.w32(edi, v); esi = esi.wrapping_add(4); edi = edi.wrapping_add(4); ecx -= 1; } } else { self.m.copy(edi, esi, n); esi = esi.wrapping_add(n); edi = edi.wrapping_add(n); ecx = 0; } }
                esi = self.m.r32(esp.wrapping_add(0x44));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(0x7370)); fl_b = ebx;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) > (fl_b as i32)) as u32) & 0xFF);
                fl_a = (((self.m.r8(esi.wrapping_add(0x1E)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                self.m.w32(esp.wrapping_add(0x1C), (ecx));
                if fl_a == fl_b { pc = 0x50C05E; continue; }
                pc = 0x50C049;
                continue;
            }
            0x50C049 => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                edi = self.m.r32(esi.wrapping_add(0x24));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x1C), (ebx));
                pc = 0x50C12A;
                continue;
            }
            0x50C05E => {
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x50C113; continue; }
                pc = 0x50C066;
                continue;
            }
            0x50C066 => {
                ecx = self.m.r32(eax.wrapping_add(0x24));
                fl_a = (((self.m.r8(ecx.wrapping_add(0xD937)) as u32)) & 0xFF); fl_b = (((ebx & 0xFF)) & 0xFF);
                if fl_a == fl_b { pc = 0x50C09A; continue; }
                pc = 0x50C071;
                continue;
            }
            0x50C071 => {
                fl_a = (((self.m.r8(edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x765)) as u32) & 1) & 0xFF); fl_b = 0;
                esi = self.m.r32(eax.wrapping_add(0x50C));
                if fl_a == 0 { pc = 0x50C08F; continue; }
                pc = 0x50C081;
                continue;
            }
            0x50C081 => {
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C08D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541a50(&mut r) { self.gen_bt.push(0x50C08D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C08D);
                pc = 0x50C0CE;
                continue;
            }
            0x50C08F => {
                fl_a = self.m.r32(esi); fl_b = ebx;
                if fl_a == fl_b { pc = 0x50C0D6; continue; }
                pc = 0x50C093;
                continue;
            }
            0x50C093 => {
                eax = self.m.r32(esi.wrapping_add(8));
                edi = self.m.r32(eax);
                pc = 0x50C0F9;
                continue;
            }
            0x50C09A => {
                ecx = self.m.r32(eax.wrapping_add(0x72F0));
                ecx = ecx.wrapping_mul(0x19660D);
                let addo = 0x3C6EF35F;
                ecx = ecx.wrapping_add(0x3C6EF35F);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x72F0), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                esi = self.m.r32(eax.wrapping_add(0x50C));
                edx = esp.wrapping_add(0x20);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                fl_c = (ecx >> (8 - 1)) & 1;
                ecx = (ecx >> (8 & 31));
                fl_a = ecx; fl_b = 0;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x20), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C0CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5419c0(&mut r) { self.gen_bt.push(0x50C0CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C0CE);
                pc = 0x50C0CE;
                continue;
            }
            0x50C0CE => {
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x50C0F5; continue; }
                pc = 0x50C0D2;
                continue;
            }
            0x50C0D2 => {
                eax = self.m.r32(esp.wrapping_add(0x14));
                pc = 0x50C0D6;
                continue;
            }
            0x50C0D6 => {
                ecx = esp.wrapping_add(0x20);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x53F300; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esp.wrapping_add(0x1C);
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C0EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_53f790(&mut r) { self.gen_bt.push(0x50C0EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C0EB);
                edi = self.m.r32(esp.wrapping_add(0x20));
                edx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x50C12E;
                continue;
            }
            0x50C0F5 => {
                edi = self.m.r32(esp.wrapping_add(0x20));
                pc = 0x50C0F9;
                continue;
            }
            0x50C0F9 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C100);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541a70(&mut r) { self.gen_bt.push(0x50C100); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C100);
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = edi & 0xFFFF;
                fl_a = edi; fl_b = 0;
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                fl_c = ((edi as u64) >> (32 - 16)) as u32 & 1;
                edi = edi.wrapping_shl(0x10 & 31);
                fl_a = edi; fl_b = 0;
                pc = 0x50C126;
                continue;
            }
            0x50C113 => {
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                edi = 0xD8F00000;
                pc = 0x50C126;
                continue;
            }
            0x50C126 => {
                edx = self.m.r32(esp.wrapping_add(0x18));
                pc = 0x50C12A;
                continue;
            }
            0x50C12A => {
                self.m.w32(esp.wrapping_add(0x14), (eax));
                pc = 0x50C12E;
                continue;
            }
            0x50C12E => {
                eax = self.m.r32(esp.wrapping_add(0x44));
                self.m.w32(ebp.wrapping_add(0x144), (ebx));
                ecx = (self.m.r16(eax.wrapping_add(0x1C)) as u32);
                eax = self.m.r32(esp.wrapping_add(0x3C));
                self.m.w32(ebp.wrapping_add(0x148), (ecx));
                ecx = self.m.r32(esp.wrapping_add(0x40));
                self.m.w32(ebp.wrapping_add(0xFC), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(ebp.wrapping_add(0x100), (ecx));
                self.m.w32(ebp.wrapping_add(0x340), (ebx));
                self.m.w32(ebp.wrapping_add(0x14C), (ebx));
                self.m.w32(ebp.wrapping_add(0x13C), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x24));
                edx = (self.m.r8(ecx.wrapping_add(edx.wrapping_mul(1)).wrapping_sub(0x767)) as u32);
                self.m.w32(ebp.wrapping_add(0x10C), (edx));
                esi = 1;
                self.m.w32(ebp.wrapping_add(0x2C8), (ebx));
                self.m.w32(ebp.wrapping_add(0x2CC), (ebx));
                self.m.w32(ebp.wrapping_add(0x2D0), (ebx));
                self.m.w32(ebp.wrapping_add(0x2D4), (ebx));
                self.m.w32(ebp.wrapping_add(0x150), (ebx));
                self.m.w32(ebp.wrapping_add(0x194), (ebx));
                self.m.w32(ebp.wrapping_add(0x164), (ebx));
                self.m.w32(ebp.wrapping_add(0x154), (ebx));
                self.m.w32(ebp.wrapping_add(0x104), (ebx));
                self.m.w32(ebp.wrapping_add(0x108), (ebx));
                self.m.w32(ebp.wrapping_add(0x198), (ebx));
                self.m.w32(ebp.wrapping_add(0x19C), (esi));
                self.m.w32(ebp.wrapping_add(0x1AC), (ebx));
                self.m.w32(ebp.wrapping_add(0x2DC), (ebx));
                self.m.w32(ebp.wrapping_add(0x140), (ebx));
                self.m.w32(ebp.wrapping_add(0x1F8), (0x10000));
                self.m.w32(ebp.wrapping_add(0x1FC), (ebx));
                self.m.w32(ebp.wrapping_add(0x328), (ebx));
                ecx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(ebp.wrapping_add(0x32C), (ecx));
                self.m.w32(ebp.wrapping_add(0x330), (ebx));
                self.m.w32(ebp.wrapping_add(0x334), (ebx));
                self.m.w8(ebp.wrapping_add(0x338), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x339), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x33A), ((ebx & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_add(0x33B), ((ebx & 0xFF)) as u8);
                self.m.w32(ebp.wrapping_add(0x33C), (ebx));
                self.m.w32(ebp.wrapping_add(0x1E4), (0x800000));
                self.m.w32(ebp.wrapping_add(0x1E8), (ebx));
                self.m.w32(ebp.wrapping_add(0x160), (ebx));
                self.m.w32(ebp.wrapping_add(0x1BC), (ebx));
                self.m.w32(ebp.wrapping_add(0x168), (ebx));
                self.m.w32(ebp.wrapping_add(0x16C), (ebx));
                self.m.w32(ebp.wrapping_add(0x18C), (ebx));
                ecx = (self.m.r8(eax.wrapping_add(0x7E40)) as u32);
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = esi;
                edx = edx.wrapping_add(esi);
                fl_a = edx; fl_b = addo;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x20;
                fl_a = edx; fl_b = 0;
                fl_a = (((ecx & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = esi;
                ecx = ecx.wrapping_add(esi);
                fl_a = ecx; fl_b = addo;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx & 0x10;
                fl_a = ecx; fl_b = 0;
                edx = edx | ecx;
                fl_a = edx; fl_b = 0;
                ecx = self.m.r32(esp.wrapping_add(0x14));
                edx = edx | 0x21CCE;
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x190), (edx));
                edx = self.m.r32(eax.wrapping_add(0x5CC));
                self.m.w32(ebp.wrapping_add(0x1A4), (edx));
                eax = self.m.r32(eax.wrapping_add(0x77C0));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((ecx as i32) >> (16 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (0x10 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50C2AC; continue; }
                pc = 0x50C2A4;
                continue;
            }
            0x50C2A4 => {
                self.m.w32(ebp.wrapping_add(0x1A8), (esi));
                pc = 0x50C2B6;
                continue;
            }
            0x50C2AC => {
                self.m.w32(ebp.wrapping_add(0x1A8), (0xFFFFFFFF));
                pc = 0x50C2B6;
                continue;
            }
            0x50C2B6 => {
                eax = self.m.r32(ebp.wrapping_add(0x1A8));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x1B0), (eax));
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(esp.wrapping_add(0x20), (eax));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = eax.wrapping_mul(0x660D);
                eax = eax & 0xFFFF;
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                ecx = 0x64;
                { let n = (((edx as u64) << 32) | eax as u64) as i64; let d = ecx as i32 as i64; if d == 0 { return Err(Gap::Insn(0x50C2E1)); } eax = (n / d) as u32; edx = (n % d) as u32; }
                self.m.w32(ebp.wrapping_add(0x224), (ebx));
                self.m.w32(ebp.wrapping_add(0x228), (ebx));
                self.m.w32(ebp.wrapping_add(0x22C), (ebx));
                self.m.w32(ebp.wrapping_add(0x230), (ebx));
                self.m.w32(ebp.wrapping_add(0x220), (ebx));
                self.m.w32(ebp.wrapping_add(0x234), (ebx));
                self.m.w32(ebp.wrapping_add(0x238), (ebx));
                self.m.w32(ebp.wrapping_add(0x23C), (ebx));
                self.m.w32(ebp.wrapping_add(0x240), (ebx));
                self.m.w32(ebp.wrapping_add(0x244), (ebx));
                self.m.w32(ebp.wrapping_add(0x248), (ebx));
                self.m.w32(ebp.wrapping_add(0x24C), (0x8000));
                self.m.w32(ebp.wrapping_add(0x20C), (ebx));
                self.m.w32(ebp.wrapping_add(0x210), (ebx));
                self.m.w32(ebp.wrapping_add(0x214), (ebx));
                self.m.w32(ebp.wrapping_add(0x218), (ebx));
                self.m.w32(ebp.wrapping_add(0x21C), (ebx));
                self.m.w32(ebp.wrapping_add(0x1C0), (ebx));
                self.m.w32(ebp.wrapping_add(0x1A0), (ebx));
                self.m.w32(ebp.wrapping_add(0x250), (ebx));
                self.m.w32(ebp.wrapping_add(0x254), (ebx));
                self.m.w32(ebp.wrapping_add(0x258), (ebx));
                self.m.w32(ebp.wrapping_add(0x264), (ebx));
                self.m.w32(ebp.wrapping_add(0x25C), (ebx));
                self.m.w32(ebp.wrapping_add(0x324), (ebx));
                self.m.w32(ebp.wrapping_add(0x260), (0x1A4));
                self.m.w32(ebp.wrapping_add(0x268), (ebx));
                self.m.w32(ebp.wrapping_add(0x26C), (ebx));
                self.m.w32(ebp.wrapping_add(0x270), (0x8000));
                self.m.w32(ebp.wrapping_add(0x204), (ebx));
                self.m.w32(ebp.wrapping_add(0x2B0), (ebx));
                self.m.w32(ebp.wrapping_add(0x200), (ebx));
                self.m.w32(ebp.wrapping_add(0x1D4), (ebx));
                self.m.w32(ebp.wrapping_add(0x1D8), (ebx));
                self.m.w32(ebp.wrapping_add(0x1DC), (ebx));
                self.m.w32(ebp.wrapping_add(0x1E0), (ebx));
                self.m.w32(ebp.wrapping_add(0x1B4), (ebx));
                self.m.w32(ebp.wrapping_add(0x1B8), (ebx));
                self.m.w32(ebp.wrapping_add(0x2A0), (ebx));
                self.m.w32(ebp.wrapping_add(0x29C), (esi));
                self.m.w32(ebp.wrapping_add(0x280), (ebx));
                self.m.w32(ebp.wrapping_add(0x28C), (ebx));
                self.m.w32(ebp.wrapping_add(0x290), (ebx));
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x284), (eax));
                self.m.w32(ebp.wrapping_add(0x288), (eax));
                let addo = 0xC8;
                edx = edx.wrapping_add(0xC8);
                fl_a = edx; fl_b = addo;
                self.m.w32(ebp.wrapping_add(0x2B4), (edx));
                self.m.w32(ebp.wrapping_add(0x294), (ebx));
                self.m.w32(ebp.wrapping_add(0x2D8), (ebx));
                self.m.w32(ebp.wrapping_add(0x174), (ebx));
                self.m.w32(ebp.wrapping_add(0x170), (ebx));
                self.m.w32(ebp.wrapping_add(0x36C), (ebx));
                self.m.w32(ebp.wrapping_add(0x2A8), (ebx));
                self.m.w32(ebp.wrapping_add(0x2AC), (ebx));
                self.m.w32(ebp.wrapping_add(0x2B8), (ebx));
                self.m.w32(ebp.wrapping_add(0x15C), (ebx));
                self.m.w32(ebp.wrapping_add(0x1C4), (ebx));
                self.m.w32(ebp.wrapping_add(0x1C8), (ebx));
                self.m.w32(ebp.wrapping_add(0x2BC), (2));
                self.m.w32(ebp.wrapping_add(0x2C0), (ebx));
                self.m.w32(ebp.wrapping_add(0x2C4), (3));
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x77C0));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x2E0), (eax));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(eax.wrapping_add(0x77C4));
                fl_c = ((eax as u64) >> (32 - 16)) as u32 & 1;
                eax = eax.wrapping_shl(0x10 & 31);
                fl_a = eax; fl_b = 0;
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                fl_a = eax; fl_b = edx;
                eax = eax.wrapping_sub(edx);
                fl_c = (((eax as i32) >> (1 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (1 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x2E4), (eax));
                self.m.w32(ebp.wrapping_add(0x2E8), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = self.m.r32(eax.wrapping_add(0x3600));
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                fl_a = ecx; fl_b = ebx;
                if fl_a != fl_b { pc = 0x50C4B3; continue; }
                pc = 0x50C4AE;
                continue;
            }
            0x50C4AE => {
                ecx = ecx | 0xFFFFFFFF;
                fl_a = ecx; fl_b = 0;
                pc = 0x50C4DF;
                continue;
            }
            0x50C4B3 => {
                edx = self.m.r32(eax.wrapping_add(0x3004));
                let addo = 0xFFFFFFFF;
                ecx = ecx.wrapping_add(0xFFFFFFFF);
                fl_a = ecx; fl_b = addo;
                self.m.w32(eax.wrapping_add(0x3000), (ecx));
                ecx = self.m.r32(eax.wrapping_add(ecx.wrapping_mul(4)));
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x2000), (edx));
                edx = self.m.r32(eax.wrapping_add(0x3004));
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(4)).wrapping_add(0x1000), (ecx));
                let addo = esi;
                { let v = (self.m.r32(eax.wrapping_add(0x3004)).wrapping_add(esi)); self.m.w32(eax.wrapping_add(0x3004), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x3004)); fl_b = addo;
                pc = 0x50C4DF;
                continue;
            }
            0x50C4DF => {
                self.m.w32(ebp.wrapping_add(0x158), (ecx));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x600;
                eax = eax.wrapping_add(0x600);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C4F3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_541790(&mut r) { self.gen_bt.push(0x50C4F3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C4F3);
                eax = self.m.r32(ebp.wrapping_add(0xFC));
                ecx = self.m.r32(ebp.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                esi = self.m.r32(esp.wrapping_add(0x44));
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x4128), (ebx));
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = esi.wrapping_add(3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_add(0x2F0);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C52D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x50C52D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C52D);
                edx = self.m.r32(ebp.wrapping_add(0xFC));
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                edx = edx.wrapping_mul(0xBB8);
                ecx = self.m.r32(eax.wrapping_add(0x24));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                { let v = 0x11; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = edx.wrapping_add(ecx.wrapping_mul(1)).wrapping_sub(0x762);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_add(0x301);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C558);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d34f0(&mut r) { self.gen_bt.push(0x50C558); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C558);
                ecx = (self.m.r16(esi) as u32);
                fl_c = ((ecx as u64) >> (32 - 16)) as u32 & 1;
                ecx = ecx.wrapping_shl(0x10 & 31);
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x178), (ecx));
                edx = (self.m.r16(esi) as u32);
                fl_c = ((edx as u64) >> (32 - 16)) as u32 & 1;
                edx = edx.wrapping_shl(0x10 & 31);
                fl_a = edx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x17C), (edx));
                self.m.w32(ebp.wrapping_add(0x180), (ebx));
                self.m.w32(ebp.wrapping_add(0x184), (ebx));
                self.m.w32(ebp.wrapping_add(0x188), (ebx));
                self.m.w32(ebp.wrapping_add(0x3F8), (ebx));
                eax = self.m.r32(ebp.wrapping_add(0xFC));
                ecx = self.m.r32(ebp.wrapping_add(0x100));
                eax = eax.wrapping_mul(0x51C);
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                ecx = ecx.wrapping_mul(0x9C);
                let addo = ecx;
                eax = eax.wrapping_add(ecx);
                fl_a = eax; fl_b = addo;
                eax = self.m.r32(eax.wrapping_add(edx.wrapping_mul(1)).wrapping_add(0x40EC));
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = 0x270F;
                if fl_a <= fl_b { pc = 0x50C5C8; continue; }
                pc = 0x50C5B6;
                continue;
            }
            0x50C5B6 => {
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                ecx = (ecx & !0xFF) | ((((fl_a as i32) < (fl_b as i32)) as u32) & 0xFF);
                fl_a = ecx; fl_b = 1;
                ecx = ecx.wrapping_sub(1);
                ecx = ecx & 0x270F;
                fl_a = ecx; fl_b = 0;
                eax = ecx;
                pc = 0x50C5C8;
                continue;
            }
            0x50C5C8 => {
                edx = ebp.wrapping_add(0x312);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C5D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_565ad0(&mut r) { self.gen_bt.push(0x50C5D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C5D4);
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                eax = (eax & !0xFF) | (((self.m.r8(eax.wrapping_add(0x7E40)) as u32)) & 0xFF);
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((2) & 0xFF);
                ecx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                ecx = ecx.wrapping_add(1);
                fl_a = ecx; fl_b = addo;
                fl_a = 0; fl_b = ecx;
                ecx = 0u32.wrapping_sub(ecx);
                ecx = ecx & 0x20;
                fl_a = ecx; fl_b = 0;
                fl_a = (((eax & 0xFF)) & 0xFF); fl_b = ((8) & 0xFF);
                eax = self.m.r32(esp.wrapping_add(0x14));
                edx = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                let addo = 1;
                edx = edx.wrapping_add(1);
                fl_a = edx; fl_b = addo;
                fl_a = 0; fl_b = edx;
                edx = 0u32.wrapping_sub(edx);
                edx = edx & 0x10;
                fl_a = edx; fl_b = 0;
                ecx = ecx | edx;
                fl_a = ecx; fl_b = 0;
                ecx = ecx | 0x420CC6;
                fl_a = ecx; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x274), (ecx));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                self.m.w32(ebp.wrapping_add(0x34), (2));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C616);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fe070(&mut r) { self.gen_bt.push(0x50C616); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C616);
                esi = self.m.r32(esp.wrapping_add(0x14));
                ecx = self.m.r32(ebp.wrapping_add(0x274));
                self.m.w32(ebp.wrapping_add(0x34), (ecx));
                eax = edi.wrapping_add(esi.wrapping_mul(1));
                edx = if (eax as i32) < 0 { 0xFFFF_FFFF } else { 0 };
                edx = edx & 0xFF;
                fl_a = edx; fl_b = 0;
                let addo = edx;
                eax = eax.wrapping_add(edx);
                fl_a = eax; fl_b = addo;
                ecx = eax;
                fl_c = (((ecx as i32) >> (8 - 1)) as u32) & 1;
                ecx = (((ecx as i32) >> (8 & 31)) as u32);
                fl_a = ecx; fl_b = 0;
                ecx = ecx & 0xFFFF;
                fl_a = ecx; fl_b = 0;
                eax = 0x66666667;
                { let p = (eax as i32 as i64) * (ecx as u32 as i32 as i64); eax = p as u32; edx = (p >> 32) as u32; }
                fl_c = (((edx as i32) >> (3 - 1)) as u32) & 1;
                edx = (((edx as i32) >> (3 & 31)) as u32);
                fl_a = edx; fl_b = 0;
                eax = edx;
                fl_c = (eax >> (31 - 1)) & 1;
                eax = (eax >> (0x1F & 31));
                fl_a = eax; fl_b = 0;
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                ecx = edx.wrapping_add(eax.wrapping_mul(1)).wrapping_add(0xC000);
                self.m.w32(ebp.wrapping_add(0x54), (ecx));
                self.m.w32(ebp.wrapping_add(0x6C), (0x9999));
                self.m.w32(ebp.wrapping_add(0x70), (ebx));
                eax = 1;
                self.m.w32(ebp.wrapping_add(0xA8), (0x20000));
                self.m.w32(ebp.wrapping_add(0x40), (eax));
                self.m.w32(ebp.wrapping_add(0x3C), (eax));
                if fl_a != fl_b { pc = 0x50C6E1; continue; }
                pc = 0x50C678;
                continue;
            }
            0x50C678 => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(esp.wrapping_add(0x20));
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                if (fl_a as i32) >= (fl_b as i32) { pc = 0x50C6E1; continue; }
                pc = 0x50C687;
                continue;
            }
            0x50C687 => {
                pc = 0x50C690;
                continue;
            }
            0x50C690 => {
                ecx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(ecx.wrapping_add(0x528));
                edx = self.m.r32(ebp.wrapping_add(0x34));
                ecx = self.m.r32(ebp.wrapping_add(0xDC));
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C6AD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4fb9d0(&mut r) { self.gen_bt.push(0x50C6AD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C6AD);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x50C6E1; continue; }
                pc = 0x50C6B1;
                continue;
            }
            0x50C6B1 => {
                self.m.w32(ebp.wrapping_add(0x84), (esi));
                self.m.w32(ebp.wrapping_add(0x88), (edi));
                fl_a = self.m.r32(ebp.wrapping_add(0xAC)); fl_b = ebx;
                if (fl_a as i32) <= (fl_b as i32) { pc = 0x50C6CB; continue; }
                pc = 0x50C6C5;
                continue;
            }
            0x50C6C5 => {
                self.m.w32(ebp.wrapping_add(0xAC), (ebx));
                pc = 0x50C6CB;
                continue;
            }
            0x50C6CB => {
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                let addo = 0x10000;
                edi = edi.wrapping_add(0x10000);
                fl_a = edi; fl_b = addo;
                eax = edi;
                fl_c = (((eax as i32) >> (16 - 1)) as u32) & 1;
                eax = (((eax as i32) >> (0x10 & 31)) as u32);
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = self.m.r32(edx.wrapping_add(0x5E0));
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50C690; continue; }
                pc = 0x50C6E1;
                continue;
            }
            0x50C6E1 => {
                { let v = 0x184; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C6EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae3(&mut r) { self.gen_bt.push(0x50C6EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C6EB);
                let addo = 4;
                esp = esp.wrapping_add(4);
                fl_a = esp; fl_b = addo;
                { let v = 0x164; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C6FC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x50C6FC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C6FC);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x50C726; continue; }
                pc = 0x50C703;
                continue;
            }
            0x50C703 => {
                eax = self.m.r32(ebp.wrapping_add(0x2C));
                self.m.w32(esi, (0x6640CC));
                self.m.w32(esi.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(0xC), (ebx));
                self.m.w32(esi.wrapping_add(0x10), (ebx));
                self.m.w32(esi.wrapping_add(0x14), (ebx));
                self.m.w32(esi.wrapping_add(0x18), (ebx));
                self.m.w32(esi.wrapping_add(8), (ebx));
                self.m.w32(esi.wrapping_add(0x1C), (ebx));
                self.m.w32(esi.wrapping_add(0x20), (ebx));
                pc = 0x50C728;
                continue;
            }
            0x50C726 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x50C728;
                continue;
            }
            0x50C728 => {
                self.m.w32(ebp.wrapping_add(0x368), (esi));
                esi = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C735);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50cf10(&mut r) { self.gen_bt.push(0x50C735); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C735);
                fl_a = self.m.r32(esp.wrapping_add(0x1C)); fl_b = ebx;
                ecx = ebp;
                if fl_a != fl_b { pc = 0x50C752; continue; }
                pc = 0x50C73D;
                continue;
            }
            0x50C73D => {
                { let v = 0x65; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C744);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e850(&mut r) { self.gen_bt.push(0x50C744); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C744);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C74A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_516e90(&mut r) { self.gen_bt.push(0x50C74A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C74A);
                self.m.w32(ebp.wrapping_add(0x208), (ebx));
                pc = 0x50C767;
                continue;
            }
            0x50C752 => {
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C759);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_50e850(&mut r) { self.gen_bt.push(0x50C759); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C759);
                eax = 1;
                self.m.w32(ebp.wrapping_add(0x208), (eax));
                self.m.w32(ebp.wrapping_add(0x48), (eax));
                pc = 0x50C767;
                continue;
            }
            0x50C767 => {
                eax = self.m.r32(esp.wrapping_add(0x3C));
                ebx = self.m.r32(esp.wrapping_add(0x40));
                fl_c = ((eax as u64) >> (32 - 4)) as u32 & 1;
                eax = eax.wrapping_shl(4 & 31);
                fl_a = eax; fl_b = 0;
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                edi = 2;
                self.m.w32(ebp.wrapping_add(0x1C), (edi));
                self.m.w32(ebp.wrapping_add(0x18), (eax));
                ecx = self.m.r32(ebp.wrapping_add(0x24));
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x50C78B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5406a0(&mut r) { self.gen_bt.push(0x50C78B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x50BFB0, 0x50C78B);
                edx = self.m.r32(ebp.wrapping_add(0x2C));
                eax = self.m.r32(edx.wrapping_add(0x24));
                fl_a = self.m.r32(eax.wrapping_add(0xD778)); fl_b = 0x5D;
                if (fl_a as i32) < (fl_b as i32) { pc = 0x50C7BA; continue; }
                pc = 0x50C79A;
                continue;
            }
            0x50C79A => {
                eax = self.m.r32(esp.wrapping_add(0x38));
                ecx = self.m.r32(eax.wrapping_add(0x218));
                edx = ecx.wrapping_add(1);
                fl_a = edx; fl_b = 0x64;
                if (fl_a as i32) > (fl_b as i32) { pc = 0x50C7BA; continue; }
                pc = 0x50C7AC;
                continue;
            }
            0x50C7AC => {
                self.m.w32(eax.wrapping_add(ecx.wrapping_mul(4)).wrapping_add(0x88), (ebx));
                let addo = 1;
                { let v = (self.m.r32(eax.wrapping_add(0x218)).wrapping_add(1)); self.m.w32(eax.wrapping_add(0x218), v); }
                fl_a = self.m.r32(eax.wrapping_add(0x218)); fl_b = addo;
                pc = 0x50C7BA;
                continue;
            }
            0x50C7BA => {
                ecx = self.m.r32(esp.wrapping_add(0x24));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                let addo = 0x20;
                esp = esp.wrapping_add(0x20);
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
