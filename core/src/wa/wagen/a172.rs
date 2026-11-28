//! Part of wagen.rs (generated: do not edit).

use crate::wa::call::Regs;
use crate::wa::{Gap, Wa};

impl Wa {
    /// WA 0x5c81ec (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c81ec(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C81EC, 0);
        let mut pc = 0x5C81ECu32;
        loop {
            match pc {
            0x5C81EC => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60967A;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C81F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C81F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C81EC, 0x5C81F8);
                esi = ecx;
                { let v = 0x61D4B4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8207);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4019f0(&mut r) { self.gen_bt.push(0x5C8207); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C81EC, 0x5C8207);
                eax = ebp.wrapping_sub(0x10);
                edi = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                self.m.w32(ebp.wrapping_sub(4), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8217);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7f80(&mut r) { self.gen_bt.push(0x5C8217); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C81EC, 0x5C8217);
                ecx = self.m.r32(ebp.wrapping_sub(0x10));
                let addo = 0xFFFFFFF0;
                ecx = ecx.wrapping_add(0xFFFFFFF0);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8222);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401370(&mut r) { self.gen_bt.push(0x5C8222); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C81EC, 0x5C8222);
                self.m.w32(esi, (0x61D4B0));
                self.m.w32(esi.wrapping_add(0x10), (edi));
                self.m.w32(esi.wrapping_add(0x14), (edi));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w32(esi.wrapping_add(0x1C), (edi));
                self.m.w32(esi.wrapping_add(0x20), (edi));
                self.m.w32(esi.wrapping_add(0x24), (edi));
                self.m.w32(esi.wrapping_add(0x28), (edi));
                self.m.w32(esi.wrapping_add(0x2C), (edi));
                self.m.w32(esi.wrapping_add(0x30), (edi));
                self.m.w32(esi.wrapping_add(0x34), (edi));
                self.m.w32(esi.wrapping_add(0x38), (edi));
                self.m.w32(esi.wrapping_add(0x3C), (edi));
                self.m.w32(esi.wrapping_add(0x40), (edi));
                self.m.w32(esi.wrapping_add(0x44), (edi));
                self.m.w32(esi.wrapping_add(0x48), (edi));
                self.m.w32(esi.wrapping_add(0x4C), (edi));
                self.m.w32(esi.wrapping_add(0x50), (edi));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w32(esi.wrapping_add(0x58), (edi));
                self.m.w32(esi.wrapping_add(0x5C), (edi));
                self.m.w32(esi.wrapping_add(0x60), (edi));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C826E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C826E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C81EC, 0x5C826E);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c828a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c828a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C828A, 0);
        let mut pc = 0x5C828Au32;
        loop {
            match pc {
            0x5C828A => {
                { let v = 0xC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6096BD;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8296);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5C8296); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C8296);
                esi = ecx;
                self.m.w32(ebp.wrapping_sub(0x14), (esi));
                self.m.w32(esi, (0x61D488));
                edi = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(esi.wrapping_add(0x1C), (edi));
                self.m.w32(esi.wrapping_add(0x20), (edi));
                ebx = esi.wrapping_add(0x34);
                ecx = ebx;
                self.m.w32(esi.wrapping_add(0x24), (edi));
                self.m.w32(esi.wrapping_add(0x28), (edi));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C82B9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4019c0(&mut r) { self.gen_bt.push(0x5C82B9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C82B9);
                self.m.w32(esi.wrapping_add(0x40), (edi));
                self.m.w32(esi.wrapping_add(0x44), (edi));
                { let v = (self.m.r32(esi.wrapping_add(0x50)) | 0xFFFFFFFF); self.m.w32(esi.wrapping_add(0x50), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x50)); fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (edi));
                self.m.w32(esi.wrapping_add(0x54), (edi));
                self.m.w32(esi.wrapping_add(0x68), (edi));
                self.m.w32(esi.wrapping_add(0x6C), (edi));
                eax = (eax & !0xFF) | (((self.m.r8(ebp.wrapping_add(8)) as u32)) & 0xFF);
                { let v = 0x1000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                self.m.w32(esi.wrapping_add(0x28), (0x20));
                self.m.w32(esi.wrapping_add(0x20), (0x14));
                self.m.w32(esi.wrapping_add(0x18), (edi));
                self.m.w8(esi.wrapping_add(0x14), ((eax & 0xFF)) as u8);
                self.m.w8(ebp.wrapping_sub(4), (2) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C82F6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401da0(&mut r) { self.gen_bt.push(0x5C82F6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C82F6);
                ebx = 0;
                fl_a = 0; fl_b = 0;
                ebx = ebx.wrapping_add(1);
                fl_a = ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                pc = 0x5C831F;
                continue;
            }
            0x5C831F => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x30), (ebx));
                self.m.w32(esi.wrapping_add(0x44), (0x18));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8330);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5C8330); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C8330);
                self.m.w32(esi.wrapping_add(0x78), (eax));
                self.m.w32(esp, (0x188));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C833F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ccfbd(&mut r) { self.gen_bt.push(0x5C833F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C833F);
                ecx = eax;
                self.m.w32(ebp.wrapping_add(8), (ecx));
                fl_a = ecx; fl_b = edi;
                self.m.w8(ebp.wrapping_sub(4), (4) as u8);
                if fl_a == fl_b { pc = 0x5C8353; continue; }
                pc = 0x5C834C;
                continue;
            }
            0x5C834C => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8351);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7fc8(&mut r) { self.gen_bt.push(0x5C8351); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C8351);
                pc = 0x5C8355;
                continue;
            }
            0x5C8353 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C8355;
                continue;
            }
            0x5C8355 => {
                ecx = self.m.r32(esi.wrapping_add(0x78));
                { let v = 0x64; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(4), ((ebx & 0xFF)) as u8);
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8364);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ccfbd(&mut r) { self.gen_bt.push(0x5C8364); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C8364);
                ecx = eax;
                self.m.w32(ebp.wrapping_add(8), (ecx));
                fl_a = ecx; fl_b = edi;
                self.m.w8(ebp.wrapping_sub(4), (5) as u8);
                if fl_a == fl_b { pc = 0x5C8378; continue; }
                pc = 0x5C8371;
                continue;
            }
            0x5C8371 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8376);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c81ec(&mut r) { self.gen_bt.push(0x5C8376); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C8376);
                pc = 0x5C837A;
                continue;
            }
            0x5C8378 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C837A;
                continue;
            }
            0x5C837A => {
                ecx = self.m.r32(esi.wrapping_add(0x78));
                self.m.w32(ecx.wrapping_add(4), (eax));
                self.m.w32(esi.wrapping_add(0x7C), (ebx));
                self.m.w32(esi.wrapping_add(0x80), (edi));
                eax = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8390);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C8390); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C828A, 0x5C8390);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c8393 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c8393(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C8393, 0);
        let mut pc = 0x5C8393u32;
        loop {
            match pc {
            0x5C8393 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C839D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c828a(&mut r) { self.gen_bt.push(0x5C839D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8393, 0x5C839D);
                self.m.w32(esi, (0x61D4C8));
                eax = esi;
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

    /// WA 0x5c83c2 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c83c2(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C83C2, 0);
        let mut pc = 0x5C83C2u32;
        loop {
            match pc {
            0x5C83C2 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x6099D3;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C83CE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C83CE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C83C2, 0x5C83CE);
                { let v = 0x84; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C83D8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ccfbd(&mut r) { self.gen_bt.push(0x5C83D8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C83C2, 0x5C83D8);
                ecx = eax;
                self.m.w32(ebp.wrapping_sub(0x10), (ecx));
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = ecx; fl_b = eax;
                self.m.w32(ebp.wrapping_sub(4), (eax));
                if fl_a == fl_b { pc = 0x5C83EB; continue; }
                pc = 0x5C83E6;
                continue;
            }
            0x5C83E6 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C83EB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8393(&mut r) { self.gen_bt.push(0x5C83EB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C83C2, 0x5C83EB);
                pc = 0x5C83EB;
                continue;
            }
            0x5C83EB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C83F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C83F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C83C2, 0x5C83F0);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c83f1 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c83f1(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C83F1, 0);
        let mut pc = 0x5C83F1u32;
        loop {
            match pc {
            0x5C0BE1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6800F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x6952B0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C83F1, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C83F1 => {
                { let v = 0x5C0BFB; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B7C;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8400);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd543(&mut r) { self.gen_bt.push(0x5C8400); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C83F1, 0x5C8400);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C8409; continue; }
                pc = 0x5C8404;
                continue;
            }
            0x5C8404 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C8409 => {
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C8423; continue; }
                pc = 0x5C8410;
                continue;
            }
            0x5C8410 => {
                { let v = 0x5C83C2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = 0x6B1B78;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C841F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cd04c(&mut r) { self.gen_bt.push(0x5C841F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C83F1, 0x5C841F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C8404; continue; }
                pc = 0x5C8423;
                continue;
            }
            0x5C8423 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c8424 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c8424(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C8424, 0);
        let mut pc = 0x5C8424u32;
        loop {
            match pc {
            0x5C0BE1 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x6800F4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(4);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(4), (0x6952B0));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C0BFA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d8c87(&mut r) { self.gen_bt.push(0x5C0BFA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8424, 0x5C0BFA);
                return Err(Gap::Insn(0x5C0BFA));
            }
            0x5C8424 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8429);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C8429); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8424, 0x5C8429);
                ecx = eax;
                let addo = 0x74;
                ecx = ecx.wrapping_add(0x74);
                fl_a = ecx; fl_b = addo;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8433);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7f6c(&mut r) { self.gen_bt.push(0x5C8433); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8424, 0x5C8433);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C843C; continue; }
                pc = 0x5C8437;
                continue;
            }
            0x5C8437 => {
                pc = 0x5C0BE1;
                continue;
            }
            0x5C843C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c843d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c843d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C843D, 0);
        let mut pc = 0x5C843Du32;
        loop {
            match pc {
            0x5C843D => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8445);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C8445); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C843D, 0x5C8445);
                fl_a = self.m.r32(eax.wrapping_add(0x7C)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C8466; continue; }
                pc = 0x5C844B;
                continue;
            }
            0x5C844B => {
                eax = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(eax.wrapping_add(0x80));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a == fl_b { pc = 0x5C8466; continue; }
                pc = 0x5C845A;
                continue;
            }
            0x5C845A => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8461);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7bcf(&mut r) { self.gen_bt.push(0x5C8461); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C843D, 0x5C8461);
                self.m.w32(esi.wrapping_add(4), (eax));
                pc = 0x5C846A;
                continue;
            }
            0x5C8466 => {
                { let v = (self.m.r32(esi.wrapping_add(4)) & 0); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
                pc = 0x5C846A;
                continue;
            }
            0x5C846A => {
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

    /// WA 0x5c8470 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c8470(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C8470, 0);
        let mut pc = 0x5C8470u32;
        loop {
            match pc {
            0x5C8470 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8475);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8424(&mut r) { self.gen_bt.push(0x5C8475); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8470, 0x5C8475);
                eax = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c8479 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c8479(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C8479, 0);
        let mut pc = 0x5C8479u32;
        loop {
            match pc {
            0x5C8479 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C847E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7eb0(&mut r) { self.gen_bt.push(0x5C847E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8479, 0x5C847E);
                let addo = 0x30;
                eax = eax.wrapping_add(0x30);
                fl_a = eax; fl_b = addo;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c85e0 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c85e0(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C85E0, 0);
        let mut pc = 0x5C85E0u32;
        loop {
            match pc {
            0x5C85E0 => {
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esp.wrapping_add(0x10), (ecx));
                let tgt = self.m.r32(eax.wrapping_add(0x28));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C85EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C85EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C85E0, 0x5C85EE);
                esi = eax;
                ebp = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi); fl_b = ebp;
                if fl_a == fl_b { pc = 0x5C864E; continue; }
                pc = 0x5C85F6;
                continue;
            }
            0x5C85F6 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                edi = 0xC000;
                pc = 0x5C85FF;
                continue;
            }
            0x5C85FF => {
                eax = self.m.r32(ebx.wrapping_add(4));
                fl_a = eax; fl_b = edi;
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                if fl_a >= fl_b { pc = 0x5C8627; continue; }
                pc = 0x5C8608;
                continue;
            }
            0x5C8608 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8611);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c199d(&mut r) { self.gen_bt.push(0x5C8611); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C85E0, 0x5C8611);
                fl_a = eax; fl_b = ebp;
                if fl_a == fl_b { pc = 0x5C8646; continue; }
                pc = 0x5C8615;
                continue;
            }
            0x5C8615 => {
                { let v = self.m.r32(ebx.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = self.m.r32(ebx.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8622);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C8622); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C85E0, 0x5C8622);
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C8650;
                continue;
            }
            0x5C8627 => {
                eax = self.m.r32(esi.wrapping_add(4));
                pc = 0x5C863B;
                continue;
            }
            0x5C862C => {
                ecx = self.m.r32(eax.wrapping_add(0x10));
                ecx = self.m.r32(ecx);
                fl_a = ecx; fl_b = self.m.r32(ebx.wrapping_add(4));
                if fl_a == fl_b { pc = 0x5C8615; continue; }
                pc = 0x5C8636;
                continue;
            }
            0x5C8636 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let addo = 0x18;
                eax = eax.wrapping_add(0x18);
                fl_a = eax; fl_b = addo;
                pc = 0x5C863B;
                continue;
            }
            0x5C863B => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8642);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c199d(&mut r) { self.gen_bt.push(0x5C8642); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C85E0, 0x5C8642);
                fl_a = eax; fl_b = ebp;
                if fl_a != fl_b { pc = 0x5C862C; continue; }
                pc = 0x5C8646;
                continue;
            }
            0x5C8646 => {
                let tgt = self.m.r32(esi);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8648);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C8648); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C85E0, 0x5C8648);
                esi = eax;
                fl_a = self.m.r32(esi); fl_b = ebp;
                if fl_a != fl_b { pc = 0x5C85FF; continue; }
                pc = 0x5C864E;
                continue;
            }
            0x5C864E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C8650;
                continue;
            }
            0x5C8650 => {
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
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c86e9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c86e9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C86E9, 0);
        let mut pc = 0x5C86E9u32;
        loop {
            match pc {
            0x5C867D => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8683);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8424(&mut r) { self.gen_bt.push(0x5C8683); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C8683);
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                edi = self.m.r32(esp.wrapping_add(8));
                if fl_a == 0 { pc = 0x5C86A2; continue; }
                pc = 0x5C868E;
                continue;
            }
            0x5C868E => {
                fl_a = self.m.r32(edi); fl_b = 0;
                if fl_a != fl_b { pc = 0x5C86A2; continue; }
                pc = 0x5C8693;
                continue;
            }
            0x5C8693 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8699);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c85e0(&mut r) { self.gen_bt.push(0x5C8699); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C8699);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C86A2; continue; }
                pc = 0x5C869D;
                continue;
            }
            0x5C869D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C86A2 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C86A8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4038d0(&mut r) { self.gen_bt.push(0x5C86A8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C86A8);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C86B1; continue; }
                pc = 0x5C86AE;
                continue;
            }
            0x5C86AE => {
                eax = self.m.r32(esi.wrapping_add(0x20));
                pc = 0x5C86B1;
                continue;
            }
            0x5C86B1 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C86B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c38a1(&mut r) { self.gen_bt.push(0x5C86B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C86B8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C86C1; continue; }
                pc = 0x5C86BC;
                continue;
            }
            0x5C86BC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C86E6;
                continue;
            }
            0x5C86C1 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C86E4; continue; }
                pc = 0x5C86C5;
                continue;
            }
            0x5C86C5 => {
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C86CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5C86CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C86CC);
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C86D3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c484c(&mut r) { self.gen_bt.push(0x5C86D3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C86D3);
                fl_a = eax; fl_b = esi;
                if fl_a == fl_b { pc = 0x5C86E4; continue; }
                pc = 0x5C86D7;
                continue;
            }
            0x5C86D7 => {
                eax = self.m.r32(esi);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x100));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C86E2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C86E2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C86E2);
                pc = 0x5C86E6;
                continue;
            }
            0x5C86E4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C86E6;
                continue;
            }
            0x5C86E6 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C86E9 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C86EE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8424(&mut r) { self.gen_bt.push(0x5C86EE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C86EE);
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C86FF; continue; }
                pc = 0x5C86F5;
                continue;
            }
            0x5C86F5 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx);
                let tgt = self.m.r32(eax.wrapping_add(0x58));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C86FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C86FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C86E9, 0x5C86FE);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C86FF => {
                pc = 0x5C867D;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c8770 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c8770(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C8770, 0);
        let mut pc = 0x5C8770u32;
        loop {
            match pc {
            0x5C8704 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esp.wrapping_add(8));
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = 0x200;
                if fl_a == fl_b { pc = 0x5C872F; continue; }
                pc = 0x5C8713;
                continue;
            }
            0x5C8713 => {
                fl_a = eax; fl_b = 0xA0;
                if fl_a == fl_b { pc = 0x5C872F; continue; }
                pc = 0x5C871A;
                continue;
            }
            0x5C871A => {
                fl_a = eax; fl_b = 0xF;
                if fl_a == fl_b { pc = 0x5C872B; continue; }
                pc = 0x5C871F;
                continue;
            }
            0x5C871F => {
                fl_a = eax; fl_b = 0x118;
                if fl_a == fl_b { pc = 0x5C872B; continue; }
                pc = 0x5C8726;
                continue;
            }
            0x5C8726 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C872B => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C872F => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8736);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7eb0(&mut r) { self.gen_bt.push(0x5C8736); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8770, 0x5C8736);
                { let v = self.m.r32(esi.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = self.m.r32(esi.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ebx.wrapping_add(0x4C);
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8748);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_410360(&mut r) { self.gen_bt.push(0x5C8748); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8770, 0x5C8748);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C8758; continue; }
                pc = 0x5C874C;
                continue;
            }
            0x5C874C => {
                eax = self.m.r32(esi.wrapping_add(4));
                fl_a = eax; fl_b = self.m.r32(ebx.wrapping_add(0x54));
                if fl_a != fl_b { pc = 0x5C8758; continue; }
                pc = 0x5C8754;
                continue;
            }
            0x5C8754 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C876C;
                continue;
            }
            0x5C8758 => {
                eax = self.m.r32(esi.wrapping_add(0x14));
                self.m.w32(edi, (eax));
                eax = self.m.r32(esi.wrapping_add(0x18));
                self.m.w32(edi.wrapping_add(4), (eax));
                eax = self.m.r32(esi.wrapping_add(4));
                self.m.w32(ebx.wrapping_add(0x54), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C876C;
                continue;
            }
            0x5C876C => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C8770 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8775);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8424(&mut r) { self.gen_bt.push(0x5C8775); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8770, 0x5C8775);
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C8786; continue; }
                pc = 0x5C877C;
                continue;
            }
            0x5C877C => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(ecx);
                let tgt = self.m.r32(eax.wrapping_add(0x64));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8785);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C8785); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8770, 0x5C8785);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C8786 => {
                pc = 0x5C8704;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c8856 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c8856(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C8856, 0);
        let mut pc = 0x5C8856u32;
        loop {
            match pc {
            0x5C8812 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8819);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7eb0(&mut r) { self.gen_bt.push(0x5C8819); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8856, 0x5C8819);
                edi = eax;
                eax = 0;
                fl_a = 0; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = edi.wrapping_add(0x30);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A4E4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C882A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C882A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8856, 0x5C882A);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C8853; continue; }
                pc = 0x5C882E;
                continue;
            }
            0x5C882E => {
                fl_a = self.m.r32(edi.wrapping_add(0x34)); fl_b = 0x36A;
                if fl_a == fl_b { pc = 0x5C8850; continue; }
                pc = 0x5C8837;
                continue;
            }
            0x5C8837 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C883D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c86e9(&mut r) { self.gen_bt.push(0x5C883D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8856, 0x5C883D);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a != 0 { pc = 0x5C8850; continue; }
                pc = 0x5C8842;
                continue;
            }
            0x5C8842 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A564);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8849);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C8849); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8856, 0x5C8849);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A55C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8850);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C8850); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8856, 0x5C8850);
                pc = 0x5C8850;
                continue;
            }
            0x5C8850 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5C8853;
                continue;
            }
            0x5C8853 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5C8856 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C885B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8424(&mut r) { self.gen_bt.push(0x5C885B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8856, 0x5C885B);
                ecx = self.m.r32(eax.wrapping_add(4));
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C8867; continue; }
                pc = 0x5C8862;
                continue;
            }
            0x5C8862 => {
                eax = self.m.r32(ecx);
                pc = self.m.r32(eax.wrapping_add(0x5C));
                continue;
            }
            0x5C8867 => {
                pc = 0x5C8812;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c8e11 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c8e11(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C8E11, 0);
        let mut pc = 0x5C8E11u32;
        loop {
            match pc {
            0x5C8E11 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8E16);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8470(&mut r) { self.gen_bt.push(0x5C8E16); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8E11, 0x5C8E16);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C8E27; continue; }
                pc = 0x5C8E1A;
                continue;
            }
            0x5C8E1A => {
                eax = self.m.r32(eax.wrapping_add(0x3C));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C8E27; continue; }
                pc = 0x5C8E21;
                continue;
            }
            0x5C8E21 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C8E27);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C8E27); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C8E11, 0x5C8E27);
                pc = 0x5C8E27;
                continue;
            }
            0x5C8E27 => {
                pc = self.m.r32(0x61A4E8);
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c99ba (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c99ba(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C99BA, 0);
        let mut pc = 0x5C99BAu32;
        loop {
            match pc {
            0x5C99BA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C99BF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c7eb0(&mut r) { self.gen_bt.push(0x5C99BF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99BA, 0x5C99BF);
                eax = self.m.r32(eax.wrapping_add(0xEC));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c99c6 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c99c6(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C99C6, 0);
        let mut pc = 0x5C99C6u32;
        loop {
            match pc {
            0x5C99C6 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C99CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4038d0(&mut r) { self.gen_bt.push(0x5C99CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99C6, 0x5C99CC);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C99F8; continue; }
                pc = 0x5C99D2;
                continue;
            }
            0x5C99D2 => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x120));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C99DC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C99DC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99C6, 0x5C99DC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C99F8; continue; }
                pc = 0x5C99E0;
                continue;
            }
            0x5C99E0 => {
                eax = esi.wrapping_add(0x80);
                fl_a = self.m.r32(eax); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C99F8; continue; }
                pc = 0x5C99EB;
                continue;
            }
            0x5C99EB => {
                eax = self.m.r32(eax);
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax);
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0x64));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C99F8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C99F8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99C6, 0x5C99F8);
                pc = 0x5C99F8;
                continue;
            }
            0x5C99F8 => {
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

    /// WA 0x5c99fa (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c99fa(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C99FA, 0);
        let mut pc = 0x5C99FAu32;
        loop {
            match pc {
            0x5C99FA => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(0x61A634);
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(esp.wrapping_add(0xC));
                fl_a = ebp & ebp; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ebp;
                if fl_a != 0 { pc = 0x5C9A29; continue; }
                pc = 0x5C9A0E;
                continue;
            }
            0x5C9A0E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9A13);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c99ba(&mut r) { self.gen_bt.push(0x5C9A13); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99FA, 0x5C9A13);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C9A24; continue; }
                pc = 0x5C9A17;
                continue;
            }
            0x5C9A17 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9A1C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4038d0(&mut r) { self.gen_bt.push(0x5C9A1C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99FA, 0x5C9A1C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C9A24; continue; }
                pc = 0x5C9A20;
                continue;
            }
            0x5C9A20 => {
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5C9A42;
                continue;
            }
            0x5C9A24 => {
                esi = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5C9A3E;
                continue;
            }
            0x5C9A29 => {
                { let v = 0xFFFFFFF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9A32);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9A32); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99FA, 0x5C9A32);
                fl_a = eax & 0x40000000; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9A42; continue; }
                pc = 0x5C9A39;
                continue;
            }
            0x5C9A39 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9A3C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9A3C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99FA, 0x5C9A3C);
                esi = eax;
                pc = 0x5C9A3E;
                continue;
            }
            0x5C9A3E => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a != 0 { pc = 0x5C9A29; continue; }
                pc = 0x5C9A42;
                continue;
            }
            0x5C9A42 => {
                fl_a = esi & esi; fl_b = 0;
                edi = esi;
                eax = esi;
                if fl_a == 0 { pc = 0x5C9A53; continue; }
                pc = 0x5C9A4A;
                continue;
            }
            0x5C9A4A => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                let tgt = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9A4F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9A4F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99FA, 0x5C9A4F);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5C9A4A; continue; }
                pc = 0x5C9A53;
                continue;
            }
            0x5C9A53 => {
                fl_a = ebp & ebp; fl_b = 0;
                if fl_a != 0 { pc = 0x5C9A64; continue; }
                pc = 0x5C9A57;
                continue;
            }
            0x5C9A57 => {
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9A64; continue; }
                pc = 0x5C9A5B;
                continue;
            }
            0x5C9A5B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A54C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9A62);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9A62); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99FA, 0x5C9A62);
                esi = eax;
                pc = 0x5C9A64;
                continue;
            }
            0x5C9A64 => {
                ebx = self.m.r32(esp.wrapping_add(0x18));
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9A8F; continue; }
                pc = 0x5C9A6C;
                continue;
            }
            0x5C9A6C => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9A8C; continue; }
                pc = 0x5C9A70;
                continue;
            }
            0x5C9A70 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5C4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9A77);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9A77); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99FA, 0x5C9A77);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9A8C; continue; }
                pc = 0x5C9A7B;
                continue;
            }
            0x5C9A7B => {
                fl_a = edi; fl_b = esi;
                if fl_a == fl_b { pc = 0x5C9A8C; continue; }
                pc = 0x5C9A7F;
                continue;
            }
            0x5C9A7F => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebx, (edi));
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9A8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9A8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C99FA, 0x5C9A8A);
                pc = 0x5C9A8F;
                continue;
            }
            0x5C9A8C => {
                { let v = (self.m.r32(ebx) & 0); self.m.w32(ebx, v); }
                fl_a = self.m.r32(ebx); fl_b = 0;
                pc = 0x5C9A8F;
                continue;
            }
            0x5C9A8F => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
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

    /// WA 0x5c9a98 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c9a98(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C9A98, 0);
        let mut pc = 0x5C9A98u32;
        loop {
            match pc {
            0x5C9A98 => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9AA1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c99c6(&mut r) { self.gen_bt.push(0x5C9AA1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9A98, 0x5C9AA1);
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

    /// WA 0x5c9aa5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c9aa5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C9AA5, 0);
        let mut pc = 0x5C9AA5u32;
        loop {
            match pc {
            0x5C9AA5 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp.wrapping_sub(0x9C);
                fl_a = esp; fl_b = 0x11C;
                esp = esp.wrapping_sub(0x11C);
                eax = self.m.r32(0x696330);
                eax = eax ^ ebp;
                fl_a = eax; fl_b = 0;
                self.m.w32(ebp.wrapping_add(0x98), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xA8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xA4));
                esi = 0;
                fl_a = 0; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x80), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9ADA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c99c6(&mut r) { self.gen_bt.push(0x5C9ADA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9ADA);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = ebp.wrapping_sub(0x70);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9AE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c99fa(&mut r) { self.gen_bt.push(0x5C9AE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9AE5);
                ebx = eax;
                fl_a = ebx; fl_b = self.m.r32(ebp.wrapping_sub(0x70));
                self.m.w32(ebp.wrapping_sub(0x7C), (ebx));
                if fl_a == fl_b { pc = 0x5C9AF8; continue; }
                pc = 0x5C9AEF;
                continue;
            }
            0x5C9AEF => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9AF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9AF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9AF8);
                pc = 0x5C9AF8;
                continue;
            }
            0x5C9AF8 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x78)) & esi); self.m.w32(ebp.wrapping_sub(0x78), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x78)); fl_b = 0;
                eax = ebp.wrapping_sub(0x78);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A424);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9B06);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9B06); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9B06);
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9B2D; continue; }
                pc = 0x5C9B0A;
                continue;
            }
            0x5C9B0A => {
                let tgt = self.m.r32(0x61A2C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9B10);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9B10); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9B10);
                fl_a = self.m.r32(ebp.wrapping_sub(0x78)); fl_b = eax;
                if fl_a != fl_b { pc = 0x5C9B2D; continue; }
                pc = 0x5C9B15;
                continue;
            }
            0x5C9B15 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x376; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9B25);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9B25); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9B25);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9B2D; continue; }
                pc = 0x5C9B29;
                continue;
            }
            0x5C9B29 => {
                esi = eax;
                pc = 0x5C9B34;
                continue;
            }
            0x5C9B2D => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9B34; continue; }
                pc = 0x5C9B31;
                continue;
            }
            0x5C9B31 => {
                esi = edi.wrapping_add(0x78);
                pc = 0x5C9B34;
                continue;
            }
            0x5C9B34 => {
                { let v = (self.m.r32(ebp.wrapping_sub(0x74)) & 0); self.m.w32(ebp.wrapping_sub(0x74), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x74)); fl_b = 0;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9B52; continue; }
                pc = 0x5C9B3C;
                continue;
            }
            0x5C9B3C => {
                eax = self.m.r32(esi);
                self.m.w32(ebp.wrapping_sub(0x74), (eax));
                eax = self.m.r32(ebp.wrapping_add(0xB0));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9B52; continue; }
                pc = 0x5C9B4B;
                continue;
            }
            0x5C9B4B => {
                let addo = 0x30000;
                eax = eax.wrapping_add(0x30000);
                fl_a = eax; fl_b = addo;
                self.m.w32(esi, (eax));
                pc = 0x5C9B52;
                continue;
            }
            0x5C9B52 => {
                fl_a = (((self.m.r8(ebp.wrapping_add(0xAC)) as u32) & 0xF0) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5C9B81; continue; }
                pc = 0x5C9B5B;
                continue;
            }
            0x5C9B5B => {
                eax = self.m.r32(ebp.wrapping_add(0xAC));
                eax = eax & 0xF;
                fl_a = eax; fl_b = 0;
                fl_a = eax; fl_b = 1;
                if fl_a <= fl_b { pc = 0x5C9B7A; continue; }
                pc = 0x5C9B69;
                continue;
            }
            0x5C9B69 => {
                let addo = 0xFFFFFFFD;
                eax = eax.wrapping_add(0xFFFFFFFD);
                fl_a = eax; fl_b = addo;
                fl_a = eax; fl_b = 1;
                if fl_a > fl_b { pc = 0x5C9B81; continue; }
                pc = 0x5C9B71;
                continue;
            }
            0x5C9B71 => {
                { let v = (self.m.r32(ebp.wrapping_add(0xAC)) | 0x20); self.m.w32(ebp.wrapping_add(0xAC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xAC)); fl_b = 0;
                pc = 0x5C9B81;
                continue;
            }
            0x5C9B7A => {
                { let v = (self.m.r32(ebp.wrapping_add(0xAC)) | 0x30); self.m.w32(ebp.wrapping_add(0xAC), v); }
                fl_a = self.m.r32(ebp.wrapping_add(0xAC)); fl_b = 0;
                pc = 0x5C9B81;
                continue;
            }
            0x5C9B81 => {
                fl_a = edi & edi; fl_b = 0;
                self.m.w8(ebp.wrapping_sub(0x6C), (0) as u8);
                if fl_a == 0 { pc = 0x5C9B8E; continue; }
                pc = 0x5C9B89;
                continue;
            }
            0x5C9B89 => {
                ebx = self.m.r32(edi.wrapping_add(0x50));
                pc = 0x5C9BAD;
                continue;
            }
            0x5C9B8E => {
                ebx = ebp.wrapping_sub(0x6C);
                edi = 0x104;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebx;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A390);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9BA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9BA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9BA2);
                fl_a = eax; fl_b = edi;
                if fl_a != fl_b { pc = 0x5C9BAD; continue; }
                pc = 0x5C9BA6;
                continue;
            }
            0x5C9BA6 => {
                self.m.w8(ebp.wrapping_add(0x97), (0) as u8);
                pc = 0x5C9BAD;
                continue;
            }
            0x5C9BAD => {
                { let v = self.m.r32(ebp.wrapping_add(0xAC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x80)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x7C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9BBF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2055(&mut r) { self.gen_bt.push(0x5C9BBF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9BBF);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
                fl_a = esi & esi; fl_b = 0;
                edi = eax;
                if fl_a == 0 { pc = 0x5C9BCD; continue; }
                pc = 0x5C9BC8;
                continue;
            }
            0x5C9BC8 => {
                eax = self.m.r32(ebp.wrapping_sub(0x74));
                self.m.w32(esi, (eax));
                pc = 0x5C9BCD;
                continue;
            }
            0x5C9BCD => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x70)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5C9BDE; continue; }
                pc = 0x5C9BD3;
                continue;
            }
            0x5C9BD3 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x70)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9BDE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5C9BDE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9BDE);
                pc = 0x5C9BDE;
                continue;
            }
            0x5C9BDE => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9BE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c99c6(&mut r) { self.gen_bt.push(0x5C9BE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9BE5);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(ebp.wrapping_add(0x98));
                eax = edi;
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = ecx ^ ebp;
                fl_a = ecx; fl_b = 0;
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9BF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d956b(&mut r) { self.gen_bt.push(0x5C9BF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9AA5, 0x5C9BF8);
                let addo = 0x9C;
                ebp = ebp.wrapping_add(0x9C);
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

    /// WA 0x5c9c00 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c9c00(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C9C00, 0);
        let mut pc = 0x5C9C00u32;
        loop {
            match pc {
            0x5C9C00 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C08);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5C9C08); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C00, 0x5C9C08);
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5C9C1A; continue; }
                pc = 0x5C9C0F;
                continue;
            }
            0x5C9C0F => {
                edx = self.m.r32(eax);
                ecx = eax;
                ebp = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = self.m.r32(edx.wrapping_add(0x98));
                continue;
            }
            0x5C9C1A => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c9aa5(&mut r) { self.gen_bt.push(0x5C9C2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C00, 0x5C9C2A);
                let addo = 0x10;
                esp = esp.wrapping_add(0x10);
                fl_a = esp; fl_b = addo;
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

    /// WA 0x5c9c49 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c9c49(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C9C49, 0);
        let mut pc = 0x5C9C49u32;
        loop {
            match pc {
            0x5C9C49 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60967A;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5C9C55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C49, 0x5C9C55);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C5A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x5C9C5A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C49, 0x5C9C5A);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401cf0(&mut r) { self.gen_bt.push(0x5C9C63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C49, 0x5C9C63);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = ebp.wrapping_sub(0x10);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C72);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401ab0(&mut r) { self.gen_bt.push(0x5C9C72); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C49, 0x5C9C72);
                eax = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = eax; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5C9C7D; continue; }
                pc = 0x5C9C7A;
                continue;
            }
            0x5C9C7A => {
                eax = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5C9C7D;
                continue;
            }
            0x5C9C7D => {
                esi = self.m.r32(ebp.wrapping_sub(0x10));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C8A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c9c00(&mut r) { self.gen_bt.push(0x5C9C8A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C49, 0x5C9C8A);
                ecx = esi.wrapping_sub(0x10);
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401370(&mut r) { self.gen_bt.push(0x5C9C94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C49, 0x5C9C94);
                eax = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5C9C9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5C9C9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5C9C49, 0x5C9C9B);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5c9c9e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5c9c9e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5C9C9E, 0);
        let mut pc = 0x5C9C9Eu32;
        loop {
            match pc {
            0x5C9C9E => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ca19b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ca19b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CA19B, 0);
        let mut pc = 0x5CA19Bu32;
        loop {
            match pc {
            0x5CA19B => {
                ecx = self.m.r32(esp.wrapping_add(4));
                eax = self.m.r32(ecx);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(4));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA1A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CA1A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA19B, 0x5CA1A6);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ca1a9 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ca1a9(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CA1A9, 0);
        let mut pc = 0x5CA1A9u32;
        loop {
            match pc {
            0x5CA1A9 => {
                eax = ecx;
                ecx = 0;
                fl_a = 0; fl_b = 0;
                self.m.w32(eax, (0x61DAFC));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ca4a4 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ca4a4(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CA4A4, 0);
        let mut pc = 0x5CA4A4u32;
        loop {
            match pc {
            0x5CA4A4 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = self.m.r32(0x61A694);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0x14));
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA4BA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CA4BA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA4A4, 0x5CA4BA);
                ebx = edi.wrapping_add(8);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = ebp;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA4C3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CA4C3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA4A4, 0x5CA4C3);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA4CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6336(&mut r) { self.gen_bt.push(0x5CA4CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA4A4, 0x5CA4CA);
                fl_a = eax & 0x400000; fl_b = 0;
                if fl_a == 0 { pc = 0x5CA4D9; continue; }
                pc = 0x5CA4D1;
                continue;
            }
            0x5CA4D1 => {
                eax = self.m.r32(edi);
                ecx = self.m.r32(ebx);
                self.m.w32(edi, (ecx));
                self.m.w32(ebx, (eax));
                pc = 0x5CA4D9;
                continue;
            }
            0x5CA4D9 => {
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

    /// WA 0x5ca51b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ca51b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CA51B, 0);
        let mut pc = 0x5CA51Bu32;
        loop {
            match pc {
            0x5CA51B => {
                eax = self.m.r32(esp.wrapping_add(4));
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ecx;
                if fl_a == fl_b { pc = 0x5CA534; continue; }
                pc = 0x5CA525;
                continue;
            }
            0x5CA525 => {
                self.m.w32(eax, (0x61DAFC));
                self.m.w32(eax.wrapping_add(4), (ecx));
                self.m.w32(eax.wrapping_add(8), (ecx));
                self.m.w32(eax.wrapping_add(0xC), (ecx));
                pc = 0x5CA534;
                continue;
            }
            0x5CA534 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ca586 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ca586(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CA586, 0);
        let mut pc = 0x5CA586u32;
        loop {
            match pc {
            0x5CA586 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609834;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA592);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5CA592); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA586, 0x5CA592);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA597);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8424(&mut r) { self.gen_bt.push(0x5CA597); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA586, 0x5CA597);
                esi = eax;
                fl_a = self.m.r32(esi.wrapping_add(0x1C)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CA5EF; continue; }
                pc = 0x5CA59F;
                continue;
            }
            0x5CA59F => {
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5CA5EF; continue; }
                pc = 0x5CA5A5;
                continue;
            }
            0x5CA5A5 => {
                { let v = 0x5CDB34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA5AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CA5AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA586, 0x5CA5AF);
                { let v = 0x60; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA5B8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5CA5B8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA586, 0x5CA5B8);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = eax;
                self.m.w32(ebp.wrapping_add(8), (ecx));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5CA5E0; continue; }
                pc = 0x5CA5C6;
                continue;
            }
            0x5CA5C6 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5CA19B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5CA51B; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61D9B0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA5DE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce168(&mut r) { self.gen_bt.push(0x5CA5DE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA586, 0x5CA5DE);
                pc = 0x5CA5E2;
                continue;
            }
            0x5CA5E0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CA5E2;
                continue;
            }
            0x5CA5E2 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x1C), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA5EF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CA5EF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA586, 0x5CA5EF);
                pc = 0x5CA5EF;
                continue;
            }
            0x5CA5EF => {
                eax = self.m.r32(esi.wrapping_add(0x1C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA5F7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CA5F7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA586, 0x5CA5F7);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ca5fa (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ca5fa(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CA5FA, 0);
        let mut pc = 0x5CA5FAu32;
        loop {
            match pc {
            0x5CA5FA => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA601);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca586(&mut r) { self.gen_bt.push(0x5CA601); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CA601);
                ecx = eax;
                pc = 0x5CE1F1;
                continue;
            }
            0x5CE1F1 => {
                { let v = 8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609AF1;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE1FD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5CE1FD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE1FD);
                esi = ecx;
                edi = self.m.r32(ebp.wrapping_add(8));
                fl_a = edi & edi; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE210; continue; }
                pc = 0x5CE206;
                continue;
            }
            0x5CE206 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CE208;
                continue;
            }
            0x5CE208 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE20D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CE20D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE20D);
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CE210 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE219);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5CE219); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE219);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE208; continue; }
                pc = 0x5CE21D;
                continue;
            }
            0x5CE21D => {
                ecx = esi.wrapping_add(0x38);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE226);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf36(&mut r) { self.gen_bt.push(0x5CE226); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE226);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CE23C; continue; }
                pc = 0x5CE22A;
                continue;
            }
            0x5CE22A => {
                ecx = self.m.r32(esi.wrapping_add(0x58));
                let addo = eax;
                ecx = ecx.wrapping_add(eax);
                fl_a = ecx; fl_b = addo;
                self.m.w32(ecx, (edi));
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5CE208; continue; }
                pc = 0x5CE237;
                continue;
            }
            0x5CE237 => {
                self.m.w32(ecx.wrapping_add(4), (edi));
                pc = 0x5CE208;
                continue;
            }
            0x5CE23C => {
                { let v = 0x5CDB34; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE246);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CE246); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE246);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = esi.wrapping_add(4);
                self.m.w32(ebp.wrapping_add(8), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE255);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d0387(&mut r) { self.gen_bt.push(0x5CE255); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE255);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                if fl_a != 0 { pc = 0x5CE260; continue; }
                pc = 0x5CE25B;
                continue;
            }
            0x5CE25B => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE260);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bad(&mut r) { self.gen_bt.push(0x5CE260); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE260);
                pc = 0x5CE260;
                continue;
            }
            0x5CE260 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(esi.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE264);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CE264); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE264);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi.wrapping_add(0x38);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE26D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce0e8(&mut r) { self.gen_bt.push(0x5CE26D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE26D);
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                self.m.w32(eax, (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CE27B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0aa6(&mut r) { self.gen_bt.push(0x5CE27B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA5FA, 0x5CE27B);
                eax = self.m.r32(esi.wrapping_add(0x58));
                let addo = ebx;
                eax = eax.wrapping_add(ebx);
                fl_a = eax; fl_b = addo;
                self.m.w32(eax, (edi));
                fl_a = self.m.r32(esi.wrapping_add(0x5C)); fl_b = 2;
                if fl_a != fl_b { pc = 0x5CE28B; continue; }
                pc = 0x5CE288;
                continue;
            }
            0x5CE288 => {
                self.m.w32(eax.wrapping_add(4), (edi));
                pc = 0x5CE28B;
                continue;
            }
            0x5CE28B => {
                eax = ebx;
                pc = 0x5CE208;
                continue;
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5ca63b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ca63b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CA63B, 0);
        let mut pc = 0x5CA63Bu32;
        loop {
            match pc {
            0x5CA63B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esi.wrapping_add(4));
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5CA65C; continue; }
                pc = 0x5CA646;
                continue;
            }
            0x5CA646 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA64D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca586(&mut r) { self.gen_bt.push(0x5CA64D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA63B, 0x5CA64D);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CA65C; continue; }
                pc = 0x5CA651;
                continue;
            }
            0x5CA651 => {
                { let v = self.m.r32(esi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax.wrapping_add(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA65C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdf9d(&mut r) { self.gen_bt.push(0x5CA65C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA63B, 0x5CA65C);
                pc = 0x5CA65C;
                continue;
            }
            0x5CA65C => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA663);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CA663); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA63B, 0x5CA663);
                { let v = (self.m.r32(esi.wrapping_add(4)) & 0); self.m.w32(esi.wrapping_add(4), v); }
                fl_a = self.m.r32(esi.wrapping_add(4)); fl_b = 0;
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

    /// WA 0x5ca682 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5ca682(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CA682, 0);
        let mut pc = 0x5CA682u32;
        loop {
            match pc {
            0x5CA682 => {
                fl_a = self.m.r32(ecx.wrapping_add(4)); fl_b = 0;
                self.m.w32(ecx, (0x61DAFC));
                if fl_a == fl_b { pc = 0x5CA69A; continue; }
                pc = 0x5CA68E;
                continue;
            }
            0x5CA68E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA693);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ca63b(&mut r) { self.gen_bt.push(0x5CA693); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA682, 0x5CA693);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A06C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CA69A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CA69A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CA682, 0x5CA69A);
                pc = 0x5CA69A;
                continue;
            }
            0x5CA69A => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5caa2d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5caa2d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAA2D, 0);
        let mut pc = 0x5CAA2Du32;
        loop {
            match pc {
            0x5CAA2D => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAA58; continue; }
                pc = 0x5CAA35;
                continue;
            }
            0x5CAA35 => {
                fl_a = self.m.r32(esp.wrapping_add(0xC)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5CAA58; continue; }
                pc = 0x5CAA3C;
                continue;
            }
            0x5CAA3C => {
                eax = eax.wrapping_mul(self.m.r32(esp.wrapping_add(0xC)));
                let addo = 4;
                eax = eax.wrapping_add(4);
                fl_a = eax; fl_b = addo;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAA4A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ab8(&mut r) { self.gen_bt.push(0x5CAA4A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAA2D, 0x5CAA4A);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp.wrapping_add(4));
                edx = self.m.r32(ecx);
                self.m.w32(eax, (edx));
                self.m.w32(ecx, (eax));
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CAA58 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAA5D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0be1(&mut r) { self.gen_bt.push(0x5CAA5D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAA2D, 0x5CAA5D);
                return Err(Gap::Insn(0x5CAA5D));
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5caa5e (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5caa5e(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAA5E, 0);
        let mut pc = 0x5CAA5Eu32;
        loop {
            match pc {
            0x5CAA5E => {
                fl_a = ecx & ecx; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAA73; continue; }
                pc = 0x5CAA62;
                continue;
            }
            0x5CAA62 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5CAA63;
                continue;
            }
            0x5CAA63 => {
                esi = self.m.r32(ecx);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAA6B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0ae8(&mut r) { self.gen_bt.push(0x5CAA6B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAA5E, 0x5CAA6B);
                fl_a = esi & esi; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = esi;
                if fl_a != 0 { pc = 0x5CAA63; continue; }
                pc = 0x5CAA72;
                continue;
            }
            0x5CAA72 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CAA73;
                continue;
            }
            0x5CAA73 => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5caa74 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5caa74(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAA74, 0);
        let mut pc = 0x5CAA74u32;
        loop {
            match pc {
            0x5CAA74 => {
                fl_a = self.m.r32(esp.wrapping_add(8)); fl_b = 0x110;
                if fl_a != fl_b { pc = 0x5CAAA9; continue; }
                pc = 0x5CAA7E;
                continue;
            }
            0x5CAA7E => {
                { let v = self.m.r32(esp.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAA87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3566(&mut r) { self.gen_bt.push(0x5CAA87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAA74, 0x5CAA87);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x61DCAC; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAA92);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c78db(&mut r) { self.gen_bt.push(0x5CAA92); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAA74, 0x5CAA92);
                fl_a = eax & eax; fl_b = 0;
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5CAAA4; continue; }
                pc = 0x5CAA98;
                continue;
            }
            0x5CAA98 => {
                edx = self.m.r32(eax);
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0x148));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAAA2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAAA2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAA74, 0x5CAAA2);
                pc = 0x5CAAAB;
                continue;
            }
            0x5CAAA4 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5CAAAB;
                continue;
            }
            0x5CAAA9 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CAAAB;
                continue;
            }
            0x5CAAAB => {
                esp = esp.wrapping_add(0x14);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5caaae (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5caaae(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAAAE, 0);
        let mut pc = 0x5CAAAEu32;
        loop {
            match pc {
            0x5CAAAE => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609626;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAABA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d957a(&mut r) { self.gen_bt.push(0x5CAABA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAAAE, 0x5CAABA);
                esi = ecx;
                self.m.w32(ebp.wrapping_sub(0x10), (esi));
                self.m.w32(esi, (0x61DCCC));
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5CAAD4; continue; }
                pc = 0x5CAACF;
                continue;
            }
            0x5CAACF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAAD4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c377e(&mut r) { self.gen_bt.push(0x5CAAD4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAAAE, 0x5CAAD4);
                pc = 0x5CAAD4;
                continue;
            }
            0x5CAAD4 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAADF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3cd9(&mut r) { self.gen_bt.push(0x5CAADF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAAAE, 0x5CAADF);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAAE4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CAAE4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAAAE, 0x5CAAE4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cab28 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cab28(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAB28, 0);
        let mut pc = 0x5CAB28u32;
        loop {
            match pc {
            0x5CAB28 => {
                eax = self.m.r32(esp.wrapping_add(4));
                self.m.w32(ecx.wrapping_add(0x70), (eax));
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cab35 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cab35(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAB35, 0);
        let mut pc = 0x5CAB35u32;
        loop {
            match pc {
            0x5CAB35 => {
                eax = self.m.r32(ecx.wrapping_add(0x70));
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cab39 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cab39(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAB39, 0);
        let mut pc = 0x5CAB39u32;
        loop {
            match pc {
            0x5CAB39 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAB42);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2205(&mut r) { self.gen_bt.push(0x5CAB42); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAB39, 0x5CAB42);
                { let v = 0x20; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = esi.wrapping_add(0x54);
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi, (0x61DCCC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAB55);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9930(&mut r) { self.gen_bt.push(0x5CAB55); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAB39, 0x5CAB55);
                eax = self.m.r32(esp.wrapping_add(0x1C));
                self.m.w32(esi.wrapping_add(0x68), (eax));
                eax = self.m.r32(esp.wrapping_add(0x18));
                ecx = (eax & 0xFFFF);
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                self.m.w32(edi, (eax));
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                self.m.w32(esi.wrapping_add(0x58), (ecx));
                eax = esi;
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

    /// WA 0x5cab72 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cab72(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAB72, 0);
        let mut pc = 0x5CAB72u32;
        loop {
            match pc {
            0x5CAB72 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                fl_a = (((self.m.r8(esi.wrapping_add(0x3C)) as u32) & 0x18) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CAB87; continue; }
                pc = 0x5CAB7B;
                continue;
            }
            0x5CAB7B => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                let tgt = self.m.r32(eax.wrapping_add(0x84));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAB87);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAB87); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAB72, 0x5CAB87);
                pc = 0x5CAB87;
                continue;
            }
            0x5CAB87 => {
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A67C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAB94);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAB94); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAB72, 0x5CAB94);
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

    /// WA 0x5cab98 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cab98(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAB98, 0);
        let mut pc = 0x5CAB98u32;
        loop {
            match pc {
            0x5CAB98 => {
                esp = esp.wrapping_add(8);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cabe5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cabe5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CABE5, 0);
        let mut pc = 0x5CABE5u32;
        loop {
            match pc {
            0x5CABE5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp.wrapping_add(0xC));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CABF3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c18f8(&mut r) { self.gen_bt.push(0x5CABF3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CABE5, 0x5CABF3);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CABFC; continue; }
                pc = 0x5CABF7;
                continue;
            }
            0x5CABF7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5CAC7B;
                continue;
            }
            0x5CABFC => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAC03);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3e3d(&mut r) { self.gen_bt.push(0x5CAC03); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CABE5, 0x5CAC03);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAC11; continue; }
                pc = 0x5CAC07;
                continue;
            }
            0x5CAC07 => {
                fl_a = self.m.r32(eax.wrapping_add(0x68)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5CAC11; continue; }
                pc = 0x5CAC0D;
                continue;
            }
            0x5CAC0D => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CAC7B;
                continue;
            }
            0x5CAC11 => {
                fl_a = self.m.r32(edi.wrapping_add(4)); fl_b = 0x100;
                if fl_a != fl_b { pc = 0x5CAC73; continue; }
                pc = 0x5CAC1A;
                continue;
            }
            0x5CAC1A => {
                eax = self.m.r32(edi.wrapping_add(8));
                fl_a = eax; fl_b = 0x1B;
                if fl_a == fl_b { pc = 0x5CAC27; continue; }
                pc = 0x5CAC22;
                continue;
            }
            0x5CAC22 => {
                fl_a = eax; fl_b = 3;
                if fl_a != fl_b { pc = 0x5CAC73; continue; }
                pc = 0x5CAC27;
                continue;
            }
            0x5CAC27 => {
                { let v = 0xFFFFFFF0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A650);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAC31);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAC31); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CABE5, 0x5CAC31);
                fl_a = (((eax & 0xFF) & 4) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CAC73; continue; }
                pc = 0x5CAC35;
                continue;
            }
            0x5CAC35 => {
                { let v = 0x61DE28; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(edi); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAC41);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cdb81(&mut r) { self.gen_bt.push(0x5CAC41); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CABE5, 0x5CAC41);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAC73; continue; }
                pc = 0x5CAC45;
                continue;
            }
            0x5CAC45 => {
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A66C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAC50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAC50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CABE5, 0x5CAC50);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAC5F; continue; }
                pc = 0x5CAC54;
                continue;
            }
            0x5CAC54 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5C4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAC5B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAC5B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CABE5, 0x5CAC5B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAC73; continue; }
                pc = 0x5CAC5F;
                continue;
            }
            0x5CAC5F => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 2; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x111; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A65C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAC71);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAC71); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CABE5, 0x5CAC71);
                pc = 0x5CABF7;
                continue;
            }
            0x5CAC73 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAC7B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c1d63(&mut r) { self.gen_bt.push(0x5CAC7B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CABE5, 0x5CAC7B);
                pc = 0x5CAC7B;
                continue;
            }
            0x5CAC7B => {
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

    /// WA 0x5cac80 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cac80(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAC80, 0);
        let mut pc = 0x5CAC80u32;
        loop {
            match pc {
            0x5CAC80 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(8));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0xC));
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAC9B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6710(&mut r) { self.gen_bt.push(0x5CAC9B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAC80, 0x5CAC9B);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CACA4; continue; }
                pc = 0x5CAC9F;
                continue;
            }
            0x5CAC9F => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5CACFE;
                continue;
            }
            0x5CACA4 => {
                fl_a = edi & edi; fl_b = 0;
                if fl_a == 0 { pc = 0x5CACAD; continue; }
                pc = 0x5CACA8;
                continue;
            }
            0x5CACA8 => {
                fl_a = edi; fl_b = 0xFFFFFFFF;
                if fl_a != fl_b { pc = 0x5CACFC; continue; }
                pc = 0x5CACAD;
                continue;
            }
            0x5CACAD => {
                fl_a = (((ebx & 0xFFFF) & (ebx & 0xFFFF)) & 0xFFFF); fl_b = 0;
                if (fl_a as u16 as i16) >= 0 { pc = 0x5CACFC; continue; }
                pc = 0x5CACB2;
                continue;
            }
            0x5CACB2 => {
                fl_a = ebx; fl_b = 0xF000;
                if fl_a >= fl_b { pc = 0x5CACFC; continue; }
                pc = 0x5CACBA;
                continue;
            }
            0x5CACBA => {
                { let v = self.m.r32(esi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CACC3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CACC3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAC80, 0x5CACC3);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CACC9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5CACC9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAC80, 0x5CACC9);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CACE0; continue; }
                pc = 0x5CACCD;
                continue;
            }
            0x5CACCD => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax);
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(edx.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CACDC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CACDC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAC80, 0x5CACDC);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CAC9F; continue; }
                pc = 0x5CACE0;
                continue;
            }
            0x5CACE0 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CACE5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c8470(&mut r) { self.gen_bt.push(0x5CACE5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAC80, 0x5CACE5);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CACFC; continue; }
                pc = 0x5CACE9;
                continue;
            }
            0x5CACE9 => {
                { let v = self.m.r32(ebp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edx = self.m.r32(eax);
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(edx.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CACF8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CACF8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAC80, 0x5CACF8);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CAC9F; continue; }
                pc = 0x5CACFC;
                continue;
            }
            0x5CACFC => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CACFE;
                continue;
            }
            0x5CACFE => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

    /// WA 0x5cad21 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cad21(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAD21, 0);
        let mut pc = 0x5CAD21u32;
        loop {
            match pc {
            0x5CAD21 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD2A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CAD2A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD21, 0x5CAD2A);
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAD3A; continue; }
                pc = 0x5CAD31;
                continue;
            }
            0x5CAD31 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD3A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c9a98(&mut r) { self.gen_bt.push(0x5CAD3A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD21, 0x5CAD3A);
                pc = 0x5CAD3A;
                continue;
            }
            0x5CAD3A => {
                eax = self.m.r32(esi.wrapping_add(0x68));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAD44; continue; }
                pc = 0x5CAD41;
                continue;
            }
            0x5CAD41 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5CAD44;
                continue;
            }
            0x5CAD44 => {
                ecx = esi.wrapping_add(0x6C);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD4E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c99fa(&mut r) { self.gen_bt.push(0x5CAD4E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD21, 0x5CAD4E);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD56);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4fe0(&mut r) { self.gen_bt.push(0x5CAD56); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD21, 0x5CAD56);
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

    /// WA 0x5cad5b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cad5b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAD5B, 0);
        let mut pc = 0x5CAD5Bu32;
        loop {
            match pc {
            0x5CAD5B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD63);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c35e7(&mut r) { self.gen_bt.push(0x5CAD63); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD5B, 0x5CAD63);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD6A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c35b9(&mut r) { self.gen_bt.push(0x5CAD6A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD5B, 0x5CAD6A);
                { let v = self.m.r32(esi.wrapping_add(0x6C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A578);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAD73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD5B, 0x5CAD73);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAD82; continue; }
                pc = 0x5CAD77;
                continue;
            }
            0x5CAD77 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x6C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD82);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAD82); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD5B, 0x5CAD82);
                pc = 0x5CAD82;
                continue;
            }
            0x5CAD82 => {
                { let v = (self.m.r32(esi.wrapping_add(0x6C)) & 0); self.m.w32(esi.wrapping_add(0x6C), v); }
                fl_a = self.m.r32(esi.wrapping_add(0x6C)); fl_b = 0;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD8B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CAD8B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD5B, 0x5CAD8B);
                eax = self.m.r32(eax.wrapping_add(4));
                fl_a = eax & eax; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                if fl_a == 0 { pc = 0x5CAD9C; continue; }
                pc = 0x5CAD93;
                continue;
            }
            0x5CAD93 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAD9C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c9a98(&mut r) { self.gen_bt.push(0x5CAD9C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAD5B, 0x5CAD9C);
                pc = 0x5CAD9C;
                continue;
            }
            0x5CAD9C => {
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cae45 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cae45(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAE45, 0);
        let mut pc = 0x5CAE45u32;
        loop {
            match pc {
            0x5CAE45 => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAE50);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CAE50); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE45, 0x5CAE50);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(eax.wrapping_add(4)); fl_b = edi;
                if fl_a != fl_b { pc = 0x5CAE5B; continue; }
                pc = 0x5CAE57;
                continue;
            }
            0x5CAE57 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CAE98;
                continue;
            }
            0x5CAE5B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAE61);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4038d0(&mut r) { self.gen_bt.push(0x5CAE61); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE45, 0x5CAE61);
                fl_a = eax; fl_b = edi;
                esi = 0xE146;
                if fl_a == fl_b { pc = 0x5CAE81; continue; }
                pc = 0x5CAE6A;
                continue;
            }
            0x5CAE6A => {
                edx = self.m.r32(eax);
                ecx = ebp.wrapping_sub(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAE78);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAE78); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE45, 0x5CAE78);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAE81; continue; }
                pc = 0x5CAE7C;
                continue;
            }
            0x5CAE7C => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
                fl_a = eax; fl_b = 0;
                pc = 0x5CAE97;
                continue;
            }
            0x5CAE81 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAE86);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CAE86); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE45, 0x5CAE86);
                eax = self.m.r32(eax.wrapping_add(4));
                edx = self.m.r32(eax);
                ecx = ebp.wrapping_sub(8);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = eax;
                let tgt = self.m.r32(edx.wrapping_add(0xC));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAE97);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CAE97); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE45, 0x5CAE97);
                pc = 0x5CAE97;
                continue;
            }
            0x5CAE97 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CAE98;
                continue;
            }
            0x5CAE98 => {
                edi = self.m.r32(esp);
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

    /// WA 0x5cae9b (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cae9b(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAE9B, 0);
        let mut pc = 0x5CAE9Bu32;
        loop {
            match pc {
            0x5CAE9B => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                eax = self.m.r32(esi.wrapping_add(0x64));
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAEAD; continue; }
                pc = 0x5CAEA5;
                continue;
            }
            0x5CAEA5 => {
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAEAB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5db7(&mut r) { self.gen_bt.push(0x5CAEAB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE9B, 0x5CAEAB);
                pc = 0x5CAEB5;
                continue;
            }
            0x5CAEAD => {
                { let v = self.m.r32(esi.wrapping_add(0x58)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAEB5);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c6200(&mut r) { self.gen_bt.push(0x5CAEB5); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE9B, 0x5CAEB5);
                pc = 0x5CAEB5;
                continue;
            }
            0x5CAEB5 => {
                fl_a = eax & eax; fl_b = 0;
                ecx = esi;
                if fl_a != 0 { pc = 0x5CAEC6; continue; }
                pc = 0x5CAEBB;
                continue;
            }
            0x5CAEBB => {
                { let v = 0xFFFFFFFF; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAEC2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cab72(&mut r) { self.gen_bt.push(0x5CAEC2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE9B, 0x5CAEC2);
                eax = 0;
                fl_a = 0; fl_b = 0;
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            0x5CAEC6 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAECD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c2e88(&mut r) { self.gen_bt.push(0x5CAECD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE9B, 0x5CAECD);
                fl_a = eax & eax; fl_b = 0;
                ecx = esi;
                if fl_a == 0 { pc = 0x5CAEBB; continue; }
                pc = 0x5CAED3;
                continue;
            }
            0x5CAED3 => {
                { let v = 0xE146; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAEDD);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c62a2(&mut r) { self.gen_bt.push(0x5CAEDD); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE9B, 0x5CAEDD);
                esi = eax;
                fl_a = esi & esi; fl_b = 0;
                if fl_a == 0 { pc = 0x5CAEF7; continue; }
                pc = 0x5CAEE3;
                continue;
            }
            0x5CAEE3 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAEE8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cae45(&mut r) { self.gen_bt.push(0x5CAEE8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE9B, 0x5CAEE8);
                fl_a = 0; fl_b = eax;
                eax = 0u32.wrapping_sub(eax);
                eax = if fl_a < fl_b { 0xFFFF_FFFF } else { 0 };
                eax = eax & 5;
                fl_a = eax; fl_b = 0;
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAEF7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c643e(&mut r) { self.gen_bt.push(0x5CAEF7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAE9B, 0x5CAEF7);
                pc = 0x5CAEF7;
                continue;
            }
            0x5CAEF7 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                eax = eax.wrapping_add(1);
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

    /// WA 0x5cafd7 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cafd7(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CAFD7, 0);
        let mut pc = 0x5CAFD7u32;
        loop {
            match pc {
            0x5CAFD7 => {
                { let v = 0x3C; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x609882;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAFE3);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5CAFE3); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CAFE3);
                edi = ecx;
                self.m.w32(ebp.wrapping_sub(0x20), (edi));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5CAFFA; continue; }
                pc = 0x5CAFEF;
                continue;
            }
            0x5CAFEF => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAFF4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CAFF4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CAFF4);
                eax = self.m.r32(eax.wrapping_add(0xC));
                self.m.w32(ebp.wrapping_add(0x10), (eax));
                pc = 0x5CAFFA;
                continue;
            }
            0x5CAFFA => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CAFFF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CAFFF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CAFFF);
                esi = self.m.r32(eax.wrapping_add(0x3C));
                { let v = 0x10; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(ebp.wrapping_sub(0x28), (esi));
                self.m.w32(ebp.wrapping_sub(0x14), (ebx));
                self.m.w32(ebp.wrapping_sub(4), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB012);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5f0d(&mut r) { self.gen_bt.push(0x5CB012); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB012);
                { let v = 0x7C000; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB01C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c5f0d(&mut r) { self.gen_bt.push(0x5CB01C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB01C);
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB04B; continue; }
                pc = 0x5CB020;
                continue;
            }
            0x5CB020 => {
                eax = self.m.r32(edi);
                ecx = ebp.wrapping_sub(0x48);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = self.m.r32(eax.wrapping_add(0x12C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB02E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB02E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB02E);
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5CB039; continue; }
                pc = 0x5CB032;
                continue;
            }
            0x5CB032 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CB1C7;
                continue;
            }
            0x5CB039 => {
                { let v = self.m.r32(ebp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = self.m.r32(esi);
                ecx = ebp.wrapping_sub(0x48);
                { let v = ecx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x14));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB047);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB047); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB047);
                esi = eax;
                pc = 0x5CB04E;
                continue;
            }
            0x5CB04B => {
                esi = self.m.r32(ebp.wrapping_add(8));
                pc = 0x5CB04E;
                continue;
            }
            0x5CB04E => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB032; continue; }
                pc = 0x5CB052;
                continue;
            }
            0x5CB052 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB057);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c73d1(&mut r) { self.gen_bt.push(0x5CB057); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB057);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB060);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401cf0(&mut r) { self.gen_bt.push(0x5CB060); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB060);
                eax = ebp.wrapping_sub(0x18);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = ebp.wrapping_sub(0x1C);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w8(ebp.wrapping_sub(4), (1) as u8);
                self.m.w32(ebp.wrapping_sub(0x18), (ebx));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB075);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ceb32(&mut r) { self.gen_bt.push(0x5CB075); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB075);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                let addo = 0xC;
                esp = esp.wrapping_add(0xC);
                fl_a = esp; fl_b = addo;
                fl_a = eax; fl_b = ebx;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                fl_a = self.m.r32(0x6B1D9C); fl_b = ebx;
                eax = ecx;
                if fl_a == fl_b { pc = 0x5CB0BD; continue; }
                pc = 0x5CB089;
                continue;
            }
            0x5CB089 => {
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5CB0C1; continue; }
                pc = 0x5CB08D;
                continue;
            }
            0x5CB08D => {
                { let v = 0x2A; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5F8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB095);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB095); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB095);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CB100; continue; }
                pc = 0x5CB099;
                continue;
            }
            0x5CB099 => {
                { let v = 0x61DEF8; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x1C);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB0A6);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_40b480(&mut r) { self.gen_bt.push(0x5CB0A6); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB0A6);
                ecx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = ebx;
                ecx = (ecx & !0xFF) | (((fl_a == fl_b) as u32) & 0xFF);
                eax = ecx;
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB100; continue; }
                pc = 0x5CB0B3;
                continue;
            }
            0x5CB0B3 => {
                fl_a = (((self.m.r16(ebp.wrapping_sub(0x18)) as u32)) & 0xFFFF); fl_b = ((8) & 0xFFFF);
                if fl_a != fl_b { pc = 0x5CB0BD; continue; }
                pc = 0x5CB0BA;
                continue;
            }
            0x5CB0BA => {
                self.m.w32(ebp.wrapping_sub(0x18), (ebx));
                pc = 0x5CB0BD;
                continue;
            }
            0x5CB0BD => {
                fl_a = eax; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB100; continue; }
                pc = 0x5CB0C1;
                continue;
            }
            0x5CB0C1 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x38);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB0CA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ceafb(&mut r) { self.gen_bt.push(0x5CB0CA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB0CA);
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebp.wrapping_sub(0x38);
                self.m.w8(ebp.wrapping_sub(4), (2) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB0D9);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cea59(&mut r) { self.gen_bt.push(0x5CB0D9); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB0D9);
                ecx = ebp.wrapping_sub(0x38);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB0E1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce791(&mut r) { self.gen_bt.push(0x5CB0E1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB0E1);
                ecx = ebp.wrapping_sub(0x38);
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                self.m.w8(ebp.wrapping_sub(4), (1) as u8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB0F0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5ce783(&mut r) { self.gen_bt.push(0x5CB0F0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB0F0);
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB100; continue; }
                pc = 0x5CB0F5;
                continue;
            }
            0x5CB0F5 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A398);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB0FE);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB0FE); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB0FE);
                esi = eax;
                pc = 0x5CB100;
                continue;
            }
            0x5CB100 => {
                { let v = (self.m.r32(edi.wrapping_add(0x44)) | 0xFFFFFFFF); self.m.w32(edi.wrapping_add(0x44), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x44)); fl_b = 0;
                { let v = (self.m.r32(edi.wrapping_add(0x3C)) | 0x10); self.m.w32(edi.wrapping_add(0x3C), v); }
                fl_a = self.m.r32(edi.wrapping_add(0x3C)); fl_b = 0;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB10E);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4fe0(&mut r) { self.gen_bt.push(0x5CB10E); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB10E);
                eax = self.m.r32(ebp.wrapping_add(0xC));
                fl_a = eax; fl_b = ebx;
                if fl_a != fl_b { pc = 0x5CB119; continue; }
                pc = 0x5CB115;
                continue;
            }
            0x5CB115 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CB11C;
                continue;
            }
            0x5CB119 => {
                eax = self.m.r32(eax.wrapping_add(0x20));
                pc = 0x5CB11C;
                continue;
            }
            0x5CB11C => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = 0x5CAA74; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A504);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB12D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB12D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB12D);
                ecx = self.m.r32(ebp.wrapping_sub(0x1C));
                let addo = 0xFFFFFFF0;
                ecx = ecx.wrapping_add(0xFFFFFFF0);
                fl_a = ecx; fl_b = addo;
                esi = eax;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB13A);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_401370(&mut r) { self.gen_bt.push(0x5CB13A); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB13A);
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5CB164;
                continue;
            }
            0x5CB164 => {
                ecx = self.m.r32(ebp.wrapping_sub(0x28));
                fl_a = ecx; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB183; continue; }
                pc = 0x5CB16B;
                continue;
            }
            0x5CB16B => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB183; continue; }
                pc = 0x5CB16F;
                continue;
            }
            0x5CB16F => {
                eax = self.m.r32(ecx);
                edx = ebp.wrapping_sub(0x48);
                { let v = edx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(eax.wrapping_add(0x18));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB178);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB178); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB178);
                eax = self.m.r32(edi);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                let tgt = self.m.r32(eax.wrapping_add(0x12C));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB183);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB183); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB183);
                pc = 0x5CB183;
                continue;
            }
            0x5CB183 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB188);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c35e7(&mut r) { self.gen_bt.push(0x5CB188); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB188);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CB196; continue; }
                pc = 0x5CB18C;
                continue;
            }
            0x5CB18C => {
                eax = self.m.r32(edi);
                ecx = edi;
                let tgt = self.m.r32(eax.wrapping_add(0x114));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB196);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB196); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB196);
                pc = 0x5CB196;
                continue;
            }
            0x5CB196 => {
                fl_a = esi; fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB1A9; continue; }
                pc = 0x5CB19A;
                continue;
            }
            0x5CB19A => {
                fl_a = (((self.m.r8(edi.wrapping_add(0x3C)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a != 0 { pc = 0x5CB1A9; continue; }
                pc = 0x5CB1A0;
                continue;
            }
            0x5CB1A0 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A534);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB1A7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB1A7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB1A7);
                esi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CB1A9;
                continue;
            }
            0x5CB1A9 => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB1C0; continue; }
                pc = 0x5CB1AE;
                continue;
            }
            0x5CB1AE => {
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3A0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB1B7);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB1B7); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB1B7);
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A380);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB1C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB1C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB1C0);
                pc = 0x5CB1C0;
                continue;
            }
            0x5CB1C0 => {
                eax = 0;
                fl_a = 0; fl_b = 0;
                fl_a = esi; fl_b = ebx;
                eax = (eax & !0xFF) | (((fl_a != fl_b) as u32) & 0xFF);
                pc = 0x5CB1C7;
                continue;
            }
            0x5CB1C7 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB1CC);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CB1CC); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CAFD7, 0x5CB1CC);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cb1cf (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cb1cf(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CB1CF, 0);
        let mut pc = 0x5CB1CFu32;
        loop {
            match pc {
            0x5CB1CF => {
                { let v = 0x24; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                eax = 0x60989D;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB1DB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d95ad(&mut r) { self.gen_bt.push(0x5CB1DB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB1DB);
                esi = ecx;
                self.m.w32(ebp.wrapping_sub(0x20), (esi));
                eax = self.m.r32(esi.wrapping_add(0x60));
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                eax = self.m.r32(esi.wrapping_add(0x5C));
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB1F1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CB1F1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB1F1);
                edi = self.m.r32(eax.wrapping_add(0xC));
                ebx = 0;
                fl_a = 0; fl_b = 0;
                fl_a = self.m.r32(esi.wrapping_add(0x58)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB21A; continue; }
                pc = 0x5CB1FB;
                continue;
            }
            0x5CB1FB => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB200);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CB200); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB200);
                edi = self.m.r32(eax.wrapping_add(0xC));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(0x58)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB20F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB20F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB20F);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB217);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB217); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB217);
                self.m.w32(ebp.wrapping_sub(0x18), (eax));
                pc = 0x5CB21A;
                continue;
            }
            0x5CB21A => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x18)); fl_b = ebx;
                if fl_a == fl_b { pc = 0x5CB22B; continue; }
                pc = 0x5CB21F;
                continue;
            }
            0x5CB21F => {
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB228);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB228); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB228);
                self.m.w32(ebp.wrapping_sub(0x1C), (eax));
                pc = 0x5CB22B;
                continue;
            }
            0x5CB22B => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x1C)); fl_b = ebx;
                if fl_a != fl_b { pc = 0x5CB238; continue; }
                pc = 0x5CB230;
                continue;
            }
            0x5CB230 => {
                eax = eax | 0xFFFFFFFF;
                fl_a = eax; fl_b = 0;
                pc = 0x5CB394;
                continue;
            }
            0x5CB238 => {
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB23F);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cad21(&mut r) { self.gen_bt.push(0x5CB23F); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB23F);
                self.m.w32(ebp.wrapping_sub(0x14), (eax));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB247);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c35e7(&mut r) { self.gen_bt.push(0x5CB247); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB247);
                { let v = (self.m.r32(ebp.wrapping_sub(0x28)) & ebx); self.m.w32(ebp.wrapping_sub(0x28), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(0x28)); fl_b = 0;
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = ebx;
                self.m.w32(ebp.wrapping_sub(0x2C), (ebx));
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                if fl_a == fl_b { pc = 0x5CB2B6; continue; }
                pc = 0x5CB255;
                continue;
            }
            0x5CB255 => {
                let tgt = self.m.r32(0x61A544);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB25B);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB25B); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB25B);
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5CB2B6; continue; }
                pc = 0x5CB260;
                continue;
            }
            0x5CB260 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5C4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB269);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB269); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB269);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CB2B6; continue; }
                pc = 0x5CB26D;
                continue;
            }
            0x5CB26D => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB278);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB278); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB278);
                self.m.w32(ebp.wrapping_sub(0x2C), (1));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB284);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4038d0(&mut r) { self.gen_bt.push(0x5CB284); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB284);
                ebx = eax;
                fl_a = ebx & ebx; fl_b = 0;
                self.m.w32(ebp.wrapping_sub(0x24), (ebx));
                if fl_a == 0 { pc = 0x5CB2B6; continue; }
                pc = 0x5CB28D;
                continue;
            }
            0x5CB28D => {
                eax = self.m.r32(ebx);
                ecx = ebx;
                let tgt = self.m.r32(eax.wrapping_add(0x120));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB297);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB297); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB297);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CB2B6; continue; }
                pc = 0x5CB29B;
                continue;
            }
            0x5CB29B => {
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB2A2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c645f(&mut r) { self.gen_bt.push(0x5CB2A2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB2A2);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CB2B6; continue; }
                pc = 0x5CB2A6;
                continue;
            }
            0x5CB2A6 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB2AF);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c647a(&mut r) { self.gen_bt.push(0x5CB2AF); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB2AF);
                self.m.w32(ebp.wrapping_sub(0x28), (1));
                pc = 0x5CB2B6;
                continue;
            }
            0x5CB2B6 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) & 0); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB2C0);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c4fe0(&mut r) { self.gen_bt.push(0x5CB2C0); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB2C0);
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB2C8);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c353f(&mut r) { self.gen_bt.push(0x5CB2C8); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB2C8);
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x1C)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB2D4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cafd7(&mut r) { self.gen_bt.push(0x5CB2D4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB2D4);
                edi = 0;
                fl_a = 0; fl_b = 0;
                fl_a = eax; fl_b = edi;
                if fl_a == fl_b { pc = 0x5CB313; continue; }
                pc = 0x5CB2DA;
                continue;
            }
            0x5CB2DA => {
                fl_a = (((self.m.r8(esi.wrapping_add(0x3C)) as u32) & 0x10) & 0xFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CB2FD; continue; }
                pc = 0x5CB2E0;
                continue;
            }
            0x5CB2E0 => {
                { let v = 4; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB2EA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c631c(&mut r) { self.gen_bt.push(0x5CB2EA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB2EA);
                fl_a = (((eax & 0xFFFF) & 0x100) & 0xFFFF); fl_b = 0;
                if fl_a == 0 { pc = 0x5CB2F3; continue; }
                pc = 0x5CB2F0;
                continue;
            }
            0x5CB2F0 => {
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CB2F3;
                continue;
            }
            0x5CB2F3 => {
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB2FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c30d5(&mut r) { self.gen_bt.push(0x5CB2FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB2FB);
                edi = 0;
                fl_a = 0; fl_b = 0;
                pc = 0x5CB2FD;
                continue;
            }
            0x5CB2FD => {
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5CB313; continue; }
                pc = 0x5CB302;
                continue;
            }
            0x5CB302 => {
                { let v = 0x97; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB313);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64e1(&mut r) { self.gen_bt.push(0x5CB313); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB313);
                pc = 0x5CB313;
                continue;
            }
            0x5CB313 => {
                { let v = (self.m.r32(ebp.wrapping_sub(4)) | 0xFFFFFFFF); self.m.w32(ebp.wrapping_sub(4), v); }
                fl_a = self.m.r32(ebp.wrapping_sub(4)); fl_b = 0;
                pc = 0x5CB33E;
                continue;
            }
            0x5CB33E => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x28)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5CB34C; continue; }
                pc = 0x5CB343;
                continue;
            }
            0x5CB343 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = ebx;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB34C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c647a(&mut r) { self.gen_bt.push(0x5CB34C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB34C);
                pc = 0x5CB34C;
                continue;
            }
            0x5CB34C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x2C)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5CB35C; continue; }
                pc = 0x5CB351;
                continue;
            }
            0x5CB351 => {
                { let v = 1; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A660);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB35C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB35C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB35C);
                pc = 0x5CB35C;
                continue;
            }
            0x5CB35C => {
                fl_a = self.m.r32(ebp.wrapping_sub(0x14)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5CB375; continue; }
                pc = 0x5CB361;
                continue;
            }
            0x5CB361 => {
                let tgt = self.m.r32(0x61A5BC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB367);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB367); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB367);
                fl_a = eax; fl_b = self.m.r32(esi.wrapping_add(0x20));
                if fl_a != fl_b { pc = 0x5CB375; continue; }
                pc = 0x5CB36C;
                continue;
            }
            0x5CB36C => {
                { let v = self.m.r32(ebp.wrapping_sub(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A5C8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB375);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB375); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB375);
                pc = 0x5CB375;
                continue;
            }
            0x5CB375 => {
                eax = self.m.r32(esi);
                ecx = esi;
                let tgt = self.m.r32(eax.wrapping_add(0x60));
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB37C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB37C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB37C);
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB383);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cad5b(&mut r) { self.gen_bt.push(0x5CB383); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB383);
                fl_a = self.m.r32(esi.wrapping_add(0x58)); fl_b = edi;
                if fl_a == fl_b { pc = 0x5CB391; continue; }
                pc = 0x5CB388;
                continue;
            }
            0x5CB388 => {
                { let v = self.m.r32(ebp.wrapping_sub(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB391);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB391); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB391);
                pc = 0x5CB391;
                continue;
            }
            0x5CB391 => {
                eax = self.m.r32(esi.wrapping_add(0x44));
                pc = 0x5CB394;
                continue;
            }
            0x5CB394 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB399);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5d9619(&mut r) { self.gen_bt.push(0x5CB399); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB1CF, 0x5CB399);
                esp = esp.wrapping_add(4);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cb39a (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cb39a(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CB39A, 0);
        let mut pc = 0x5CB39Au32;
        loop {
            match pc {
            0x5CB39A => {
                eax = self.m.r32(esp.wrapping_add(8));
                fl_a = eax & eax; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                if fl_a != 0 { pc = 0x5CB3AA; continue; }
                pc = 0x5CB3A5;
                continue;
            }
            0x5CB3A5 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB3AA);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_4038d0(&mut r) { self.gen_bt.push(0x5CB3AA); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB39A, 0x5CB3AA);
                pc = 0x5CB3AA;
                continue;
            }
            0x5CB3AA => {
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = self.m.r32(esp.wrapping_add(0x14));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                self.m.w32(esi.wrapping_add(0x64), (ecx));
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB3C1);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cafd7(&mut r) { self.gen_bt.push(0x5CB3C1); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB39A, 0x5CB3C1);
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

    /// WA 0x5cb3c5 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cb3c5(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CB3C5, 0);
        let mut pc = 0x5CB3C5u32;
        loop {
            match pc {
            0x5CB3C5 => {
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(8)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = ecx;
                let tgt = self.m.r32(0x61A3C0);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB3D2);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB3D2); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB3C5, 0x5CB3D2);
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x14)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB3E4);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cb39a(&mut r) { self.gen_bt.push(0x5CB3E4); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB3C5, 0x5CB3E4);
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

    /// WA 0x5cb3e8 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cb3e8(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CB3E8, 0);
        let mut pc = 0x5CB3E8u32;
        loop {
            match pc {
            0x5CB3E8 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB3FB);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cb39a(&mut r) { self.gen_bt.push(0x5CB3FB); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB3E8, 0x5CB3FB);
                esp = esp.wrapping_add(0x10);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cb3fe (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cb3fe(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CB3FE, 0);
        let mut pc = 0x5CB3FEu32;
        loop {
            match pc {
            0x5CB3FE => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(esp.wrapping_add(8));
                fl_a = ebx & 0xFFFF0000; fl_b = 0;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = ecx;
                self.m.w32(edi.wrapping_add(0x58), (ebx));
                if fl_a != 0 { pc = 0x5CB41E; continue; }
                pc = 0x5CB412;
                continue;
            }
            0x5CB412 => {
                fl_a = self.m.r32(edi.wrapping_add(0x54)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CB41E; continue; }
                pc = 0x5CB418;
                continue;
            }
            0x5CB418 => {
                eax = (ebx & 0xFFFF);
                self.m.w32(edi.wrapping_add(0x54), (eax));
                pc = 0x5CB41E;
                continue;
            }
            0x5CB41E => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB423);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c83f1(&mut r) { self.gen_bt.push(0x5CB423); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB3FE, 0x5CB423);
                esi = self.m.r32(eax.wrapping_add(0xC));
                { let v = 5; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B4);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB430);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB430); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB3FE, 0x5CB430);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                let tgt = self.m.r32(0x61A3B8);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB438);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB438); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB3FE, 0x5CB438);
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0x18)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = eax;
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB447);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cb3c5(&mut r) { self.gen_bt.push(0x5CB447); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB3FE, 0x5CB447);
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = eax;
                let tgt = self.m.r32(0x61A3AC);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB450);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CB450); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB3FE, 0x5CB450);
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                eax = esi;
                esi = self.m.r32(esp);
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

    /// WA 0x5cb458 (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cb458(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CB458, 0);
        let mut pc = 0x5CB458u32;
        loop {
            match pc {
            0x5CB458 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esp.wrapping_add(0xC)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CB467);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cb3c5(&mut r) { self.gen_bt.push(0x5CB467); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CB458, 0x5CB467);
                esp = esp.wrapping_add(0xC);
                *r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                return Ok(());
            }
            _ => { let mut t = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp }; if let Err(e) = self.gen_dispatch(pc, &mut t) { self.gen_bt.push(pc); return Err(e); } *r = t; return Ok(()); }
            }
        }
    }

    /// WA 0x5cbf4d (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cbf4d(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CBF4D, 0);
        let mut pc = 0x5CBF4Du32;
        loop {
            match pc {
            0x5CBF4D => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(8));
                eax = ebp.wrapping_add(8);
                esi = ecx;
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CBF64);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c62c6(&mut r) { self.gen_bt.push(0x5CBF64); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBF4D, 0x5CBF64);
                fl_a = self.m.r32(ebp.wrapping_add(8)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CBF7C; continue; }
                pc = 0x5CBF6A;
                continue;
            }
            0x5CBF6A => {
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CBF73);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c628f(&mut r) { self.gen_bt.push(0x5CBF73); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBF4D, 0x5CBF73);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CBF7C; continue; }
                pc = 0x5CBF77;
                continue;
            }
            0x5CBF77 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CBF7C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bc7(&mut r) { self.gen_bt.push(0x5CBF7C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBF4D, 0x5CBF7C);
                pc = 0x5CBF7C;
                continue;
            }
            0x5CBF7C => {
                { let v = (self.m.r32(esi.wrapping_add(0xC)) & 0); self.m.w32(esi.wrapping_add(0xC), v); }
                fl_a = self.m.r32(esi.wrapping_add(0xC)); fl_b = 0;
                eax = self.m.r32(ebp.wrapping_add(8));
                self.m.w32(esi.wrapping_add(8), (edi));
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

    /// WA 0x5cbfef (transliterated)
    #[allow(unused_assignments, unused_mut, unused_variables, unreachable_code, unused_parens, clippy::all)]
    pub(in crate::wa) fn f_5cbfef(&mut self, r: &mut Regs) -> Result<(), Gap> {
        let Regs { mut eax, mut ebx, mut ecx, mut edx, mut esi, mut edi, mut ebp, mut esp } = *r;
        let (mut fl_a, mut fl_b, mut fl_c) = (0u32, 0u32, 0u32); let (mut pf_a, mut pf_b, mut pf_c) = (0u32, 0u32, 0u32);
        self.m.ctx = (0x5CBFEF, 0);
        let mut pc = 0x5CBFEFu32;
        loop {
            match pc {
            0x5CBFEF => {
                { let v = ebp; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebp = esp;
                { let v = edi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                edi = self.m.r32(ebp.wrapping_add(0x10));
                fl_a = self.m.r32(edi.wrapping_add(0x20)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CC073; continue; }
                pc = 0x5CBFFC;
                continue;
            }
            0x5CBFFC => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CC003);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c626d(&mut r) { self.gen_bt.push(0x5CC003); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBFEF, 0x5CC003);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CC073; continue; }
                pc = 0x5CC007;
                continue;
            }
            0x5CC007 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ebx = self.m.r32(ebp.wrapping_add(0xC));
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(ebp.wrapping_add(8));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = esi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CC017);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5cbf4d(&mut r) { self.gen_bt.push(0x5CC017); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBFEF, 0x5CC017);
                ecx = self.m.r32(esi.wrapping_add(4));
                eax = ebp.wrapping_add(0x10);
                { let v = eax; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CC024);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c62c6(&mut r) { self.gen_bt.push(0x5CC024); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBFEF, 0x5CC024);
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if fl_a == fl_b { pc = 0x5CC043; continue; }
                pc = 0x5CC02A;
                continue;
            }
            0x5CC02A => {
                { let v = self.m.r32(ebp.wrapping_add(0x10)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CC034);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c3ff0(&mut r) { self.gen_bt.push(0x5CC034); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBFEF, 0x5CC034);
                fl_a = eax & eax; fl_b = 0;
                if fl_a != 0 { pc = 0x5CC03D; continue; }
                pc = 0x5CC038;
                continue;
            }
            0x5CC038 => {
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CC03D);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c0bc7(&mut r) { self.gen_bt.push(0x5CC03D); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBFEF, 0x5CC03D);
                pc = 0x5CC03D;
                continue;
            }
            0x5CC03D => {
                fl_a = self.m.r32(ebp.wrapping_add(0x10)); fl_b = 0;
                if fl_a != fl_b { pc = 0x5CC056; continue; }
                pc = 0x5CC043;
                continue;
            }
            0x5CC043 => {
                ecx = self.m.r32(esi.wrapping_add(4));
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CC04C);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c628f(&mut r) { self.gen_bt.push(0x5CC04C); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBFEF, 0x5CC04C);
                fl_a = eax & eax; fl_b = 0;
                if fl_a == 0 { pc = 0x5CC071; continue; }
                pc = 0x5CC050;
                continue;
            }
            0x5CC050 => {
                { let v = ebx; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = self.m.r32(esi.wrapping_add(4)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5CC06A;
                continue;
            }
            0x5CC056 => {
                { let v = self.m.r32(edi.wrapping_add(0x20)); esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                esi = self.m.r32(esi.wrapping_add(4));
                let tgt = self.m.r32(0x61A634);
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CC062);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.gen_dispatch(tgt, &mut r) { self.gen_bt.push(0x5CC062); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBFEF, 0x5CC062);
                fl_a = self.m.r32(esi.wrapping_add(0x20)); fl_b = eax;
                if fl_a == fl_b { pc = 0x5CC071; continue; }
                pc = 0x5CC067;
                continue;
            }
            0x5CC067 => {
                { let v = 0; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                { let v = esi; esp = esp.wrapping_sub(4); self.m.w32(esp, v); }
                pc = 0x5CC06A;
                continue;
            }
            0x5CC06A => {
                ecx = edi;
                esp = esp.wrapping_sub(4); self.m.w32(esp, 0x5CC071);
                { let mut r = Regs { eax, ebx, ecx, edx, esi, edi, ebp, esp };
                  if let Err(e) = self.f_5c64bc(&mut r) { self.gen_bt.push(0x5CC071); return Err(e); }
                  eax = r.eax; ebx = r.ebx; ecx = r.ecx; edx = r.edx; esi = r.esi; edi = r.edi; ebp = r.ebp; esp = r.esp; }
                self.m.ctx = (0x5CBFEF, 0x5CC071);
                pc = 0x5CC071;
                continue;
            }
            0x5CC071 => {
                esi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                ebx = self.m.r32(esp);
                esp = esp.wrapping_add(4);
                pc = 0x5CC073;
                continue;
            }
            0x5CC073 => {
                edi = self.m.r32(esp);
                esp = esp.wrapping_add(4);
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

}
